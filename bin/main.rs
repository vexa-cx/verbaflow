use clap::{ArgMatches, Command, arg, value_parser};
use sawe::tokio;
use std::path::PathBuf;
use std::str::FromStr;
use std::io::{self, IsTerminal, Write};
use std::time::Duration;
use verbaflow::{DownloadOptions, Downloader, Language, ProgressWriter, Provider, StreamExt, VerbaFlow};



use cli_table::{format::Justify, Cell, Style, Table, TableStruct};

#[derive(Table)]
struct Model {
    #[table(justify = "Justify::Left")]
    name: &'static str,
    #[table(justify = "Justify::Left")]
    model_id: &'static str,
}

fn supported_models() -> io::Result<TableStruct> {
    let mut out: Vec<Model> = vec![];
    for &provider in Provider::ALL {
        let template = provider.template();
        out.push(Model { name: template.model, model_id: provider.name() });
    }
    Ok(out.table().title(vec![ "Name".cell().bold(true), "Model ID".cell().bold(true) ]))
}

#[derive(Table)]
struct Lang {
    #[table(justify = "Justify::Left")]
    name: &'static str,
    #[table(justify = "Justify::Center")]
    code: &'static str,
}

fn supported_langs(provider: Provider) -> io::Result<TableStruct> {
    let mut out: Vec<Lang> = vec![];
    for language in Language::from_codes(provider.template().languages) {
        out.push(Lang { name: language.name(), code: language.code() });
    }
    Ok(out.table().title(vec![ "Name".cell().bold(true), "Code".cell().bold(true) ]))
}


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    
    let args = Command::new("verbaflow")

        .about("Detect a language, Translate a language or stream a translation with VerbaFlow")

        .arg(
            arg!(--"supported-models" "List provider IDs and model names without downloading weights")
                .visible_alias("models")
                .exclusive(true),
        )

        .arg(arg!(--list "List supported languages without loading the model").exclusive(true))

        .arg(arg!([TEXT] "Text to translate (omit to run the demo)"))
        .arg(
            arg!(--detect "Print the detected language code without loading a model")
                .requires("TEXT")
                .conflicts_with_all(["from", "to", "cache"]),
        )

        .arg(arg!(--stream "Enable Message streaming"))
        .arg(arg!(--logs "Enable Logs"))
        .arg(arg!(--cache "Enable Cache"))

        .arg(arg!(--provider <PROVIDER> "Provider Model (default: Qwen3508b)"))

        .arg(arg!(--from <LANGUAGE> "Source language (default: auto)"))
        .arg(arg!(--to <LANGUAGE> "Target language (default: system language)"))

        .arg(arg!(--cwd <PATH> "working dir where models and cache get saved (default: current working dir shell starts)"))

        .arg(arg!(--download "Download the model without loading it").conflicts_with_all(["TEXT", "detect", "stream", "cache"]))
        .arg(arg!(--connections <COUNT> "Parallel download connections, 0 picks automatically").value_parser(value_parser!(usize)))
        .arg(arg!(--retries <COUNT> "Extra download attempts without progress (default: 4)").value_parser(value_parser!(u32)))
        .arg(arg!(--"stall-timeout" <SECONDS> "Longest wait for download data (default: 30)").value_parser(value_parser!(u64).range(1..)))
        .arg(arg!(--"sync-interval" <MIB> "Sync the download to disk every N MiB").value_parser(value_parser!(u64).range(1..)))
        .arg(arg!(--quiet "Hide the download progress bar"))

        .get_matches();

    
    let cwd = args.get_one::<String>("cwd").map(|a| PathBuf::from(a)).unwrap_or(std::env::current_dir()?.join("temp"));
    if !cwd.exists() {
        std::fs::create_dir_all(&cwd)?;
    }

    if args.get_one::<bool>("logs").map(|b| *b).unwrap_or(false) {
        tracing();
    }

    if args.get_flag("supported-models") {
        println!("{}", supported_models()?.display().unwrap());
        return Ok(());
    }

    let provider = args.get_one::<String>("provider").map(|a| Provider::from_str(a)).unwrap_or(Ok(Provider::Qwen3508b))?;
    if args.get_flag("list") {
        println!("{}", supported_langs(provider)?.display().unwrap());
        return Ok(());
    }

    let model_path = cwd.join("models");
    let input = args.get_one::<String>("TEXT").map(String::as_str);

    let options = download_options(&args);

    if args.get_flag("download") {
        let download = verbaflow::download_model(model_path, provider, &Downloader::new()?, options)
            .await
            .map_err(resume_hint)?;
        println!("{}", download.path.display());
        return Ok(());
    }

    let mut engine = VerbaFlow::with_options(model_path, provider, options)
        .await
        .map_err(resume_hint)?;

    let cache = args.get_one::<bool>("cache").map(|b| *b).unwrap_or(false);
    if cache {
        engine.cache_mut().set_persistent(cwd.join("verbaflow.cache"))?;
    }

    if args.get_flag("detect") {
        match input {
            Some(text) => {
                let language = engine.detect_language(text).await?;
                match language {
                    Some(lang) => {
                        println!("{}", lang.code());
                        return Ok(());
                    },
                    None => anyhow::anyhow!("could not detect language"),
                }
            },
            None => anyhow::anyhow!("add your text to translate."),
        };
    }

    let source = args.get_one::<String>("from").map(String::as_str).unwrap_or(if input.is_some() { "auto" } else { "en" });

    let sys_locale_str = sys_locale::get_locale().unwrap_or_else(|| String::from("en-US"));
    let target = args.get_one::<String>("to").map(String::as_str).or_else(|| Some(sys_locale_str.as_str())).ok_or_else(|| anyhow::anyhow!("specify a target with --to"))?;
    let streaming = args.get_one::<bool>("stream").map(|b| *b).unwrap_or(false);

    match input {
        Some(text) => match streaming {
            true => {
                let mut stream = engine.translate_stream(text, source, target).await?;
                while let Some(chunk) = stream.next().await {
                    print!("{}", chunk?);
                }
                println!();
            },
            false => {
                println!("{}", engine.translate(text, source, target).await?);
            },
        },
        None => eprintln!("set you text to translate. (verbaflow --from en --to de \"my text to translate\")"),
    }
    io::stdout().flush()?;
    engine.cache().sync()?;
    Ok(())
}



fn download_options(args: &ArgMatches) -> DownloadOptions {

    let mut options = if args.get_flag("quiet") {
        DownloadOptions::default()
    } else if args.get_flag("logs") {
        DownloadOptions::tracing()
    } else if io::stderr().is_terminal() {
        DownloadOptions::status(|status| verbaflow::print_status(&status))
    } else {
        DownloadOptions::default()
    };

    if let Some(&connections) = args.get_one::<usize>("connections") {
        options.concurrency = connections;
    }

    if let Some(&retries) = args.get_one::<u32>("retries") {
        options.retries = retries;
    }

    if let Some(&seconds) = args.get_one::<u64>("stall-timeout") {
        options.stall_timeout = Duration::from_secs(seconds);
    }

    options.sync_interval = args
        .get_one::<u64>("sync-interval")
        .map(|mib| mib.saturating_mul(1024 * 1024));

    options

}

fn resume_hint(error: verbaflow::Error) -> anyhow::Error {

    let resumable = matches!(&error, verbaflow::Error::ResumoError(source) if source.is_retryable());

    let error = anyhow::Error::from(error);

    if resumable {
        error.context("download interrupted, run again to resume")
    } else {
        error
    }

}

fn tracing() {
    tracing_subscriber::fmt()
        .with_writer(ProgressWriter::new)
        .with_target(false)
        .with_timer(tracing_subscriber::fmt::time::uptime())
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("off"))
        )
        .init()
}