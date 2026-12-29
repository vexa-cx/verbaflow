use clap::{Command, arg};
use sawe::tokio;
use std::path::PathBuf;
use std::str::FromStr;
use std::io::{self, Write};
use verbaflow::{Content, Language, Provider, StreamExt, VerbaFlow};

fn supported_models() -> io::Result<()> {
    let mut out = io::stdout().lock();
    for &provider in Provider::ALL {
        let template = provider.template();
        let note = if template
            .messages
            .iter()
            .any(|message| matches!(message.content, Content::Parts(_)))
        {
            " (requires an external backend)"
        } else {
            ""
        };
        writeln!(out, "{}\t{}{note}", provider.name(), template.model)?;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    
    let args = Command::new("verbaflow")
        .about("Detect a language or stream a translation with Qwen3.5-0.8B")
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
        .arg(arg!(--to <LANGUAGE> "Target language (default: first listed language)"))

        .arg(arg!(--cwd <PATH> "working dir where models and cache get saved (default: current working dir shell starts)"))

        .get_matches();

    
    let cwd = args.get_one::<String>("cwd").map(|a| PathBuf::from(a)).unwrap_or(std::env::current_dir()?.join("temp"));
    if !cwd.exists() {
        std::fs::create_dir_all(&cwd)?;
    }


    let logs = args.get_one::<bool>("logs").map(|b| *b).unwrap_or(false);
    if logs {
        tracing();
    }

    
    let provider = args.get_one::<String>("provider").map(|a| Provider::from_str(a)).unwrap_or(Ok(Provider::Qwen3508b))?;


    if args.get_flag("supported-models") {
        supported_models()?;
        return Ok(());
    }


    if args.get_flag("list") {
        for language in Language::from_codes(provider.template().languages) {
            println!("{}\t{}", language.code(), language.name());
        }
        return Ok(());
    }

    let model_path = cwd.join("models");
    let input = args.get_one::<String>("TEXT").map(String::as_str);

    let mut engine = VerbaFlow::new(model_path, provider).await?;

    let cache = args.get_one::<bool>("cache").map(|b| *b).unwrap_or(false);
    if cache {
        engine.cache_mut().set_persistent(cwd.join("verbaflow.cache"))?;
    }

    let input = args.get_one::<String>("TEXT").map(String::as_str);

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

    let locale = sys_locale::get_locale().unwrap_or_else(|| String::from("en-US"));
    let source = args.get_one::<String>("from").map(String::as_str).unwrap_or(if input.is_some() { "auto" } else { "en" });
    let target = args.get_one::<String>("to").map(String::as_str).or_else(|| Some(&locale)).ok_or_else(|| anyhow::anyhow!("specify a target with --to"))?;
    let streaming = args.get_one::<bool>("stream").map(|b| *b).unwrap_or(false);

    match input {
        Some(text) => match streaming {
            true => {
                let mut stream = engine.translate_stream(text, source, target).await?;
                while let Some(chunk) = stream.next().await {
                    println!("{}", chunk?);
                    io::stdout().flush()?;
                }
                println!();
            },
            false => {
                let mut result = engine.translate(text, source, target).await?;
                println!("{}", result);
                io::stdout().flush()?;
            },
        },
        None => eprintln!("set you text to translate. (verbaflow --from en --to de \"my text to translate\")"),
    }

    engine.cache().sync()?;
    Ok(())
}



fn tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("off"));
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_target(false)
        .with_timer(tracing_subscriber::fmt::time::uptime())
        .with_env_filter(filter)
        .init();
}