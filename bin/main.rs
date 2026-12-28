use std::str::FromStr;

use sawe::tokio;





fn init_tracing() {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_timer(tracing_subscriber::fmt::time::uptime())
        .with_level(true)
        .with_max_level(tracing::Level::INFO)
        .init()
}


#[tokio::main]
async fn main() -> anyhow::Result<()> {

    init_tracing();

    let model_path = std::env::current_dir()?
        .join("temp")
        .join("models");

    let engine = verbaflow::VerbaFlow::new(
        model_path,
        verbaflow::Provider::Qwen3508b
    ).await?;

    println!(
        "All Languages Supported: {:?}",
        engine.list()
    );

    let input = "Hello my Friend.";
    let source = verbaflow::Language::from_str("en")?;
    //let source = verbaflow::Language::from_str("English")?;

    //for target in engine.list_raw() {
    //    println!("{} -> {} -> {}", source.code(), target, engine.translate(input, source.code(), target).await?);
    //}

    
    println!("{} -> {} -> {}", source.code(), engine.list_raw().first().unwrap(), engine.translate(input, source.code(), engine.list_raw().first().unwrap()).await?);


    Ok(())

}