use clap::{Command, arg};
use sawe::tokio;
use std::path::PathBuf;
use std::str::FromStr;
use std::io::{self, Write};
use verbaflow::{Language, Provider, StreamExt, VerbaFlow};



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

    let mut engine = VerbaFlow::new(model_path, provider).await?;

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



fn tracing() {
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_target(false)
        .with_timer(tracing_subscriber::fmt::time::uptime())
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("off"))
        )
        .init()
}