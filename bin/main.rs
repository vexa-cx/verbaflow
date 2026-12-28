use clap::{Command, arg};
use sawe::tokio;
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
        .arg(arg!(--provider <PROVIDER> "Provider Model (default: Qwen3508b)"))
        .arg(arg!(--from <LANGUAGE> "Source language (default: auto)"))
        .arg(arg!(--to <LANGUAGE> "Target language (default: first listed language)"))
        .arg(arg!(--cache <FILE> "Save and reuse completed translations in a local file"))
        .get_matches();

    
    let str_provider = args
        .get_one::<String>("provider")
        .map(String::as_str)
        .unwrap_or("Qwen3508b");
    let provider = Provider::from_str(str_provider)?;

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

    let input = args.get_one::<String>("TEXT").map(String::as_str);
    if args.get_flag("detect") {
        let detected = input.and_then(Language::detect);
        println!("{}", detected.map_or("und", Language::code));
        return Ok(());
    }

    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("off"));
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_target(false)
        .with_timer(tracing_subscriber::fmt::time::uptime())
        .with_env_filter(filter)
        .init();

    let model_path = std::env::current_dir()?.join("temp").join("models");
    let mut engine = VerbaFlow::new(model_path, provider).await?;

    if let Some(path) = args.get_one::<String>("cache") {
        engine.cache_mut().set_persistent(path)?;
    }

    let source = args
        .get_one::<String>("from")
        .map(String::as_str)
        .unwrap_or(if input.is_some() { "auto" } else { "en" });

    let locale = sys_locale::get_locale().unwrap_or_else(|| String::from("en-US"));
    let target = args
        .get_one::<String>("to")
        .map(String::as_str)
        .or_else(|| Some(&locale))
        .ok_or_else(|| anyhow::anyhow!("specify a target with --to"))?;

    let mut stream = engine
        .translate_stream(input.unwrap_or("Hello my Friend."), source, target)
        .await?;
    while let Some(chunk) = stream.next().await {
        print!("{}", chunk?);
        io::stdout().flush()?;
    }
    println!();
    engine.cache().sync()?;
    Ok(())
}
