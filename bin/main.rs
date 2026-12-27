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
        verbaflow::Provider::Gemma31bIt
    ).await?;

    println!(
        "All Languages Supported: {:?}",
        engine.list()
    );
 
    println!(
        "Translation: {}",
        engine.translate("Hello my Friend.", "English", "German").await?
    );

    println!(
        "Translation: {}",
        engine.translate("Hello my Friend.", "English", "Arabic").await?
    );

    println!(
        "Translation: {}",
        engine.translate("Hello my Friend.", "English", "Spanish").await?
    );

    println!(
        "Translation: {}",
        engine.translate("Hello my Friend.", "English", "Hindi").await?
    );

    println!(
        "Translation: {}",
        engine.translate("Hello my Friend.", "English", "Polish").await?
    );

    println!(
        "Translation: {}",
        engine.translate("Hello my Friend.", "English", "Russian").await?
    );

    println!(
        "Translation: {}",
        engine.translate("Hello my Friend.", "English", "Turkish").await?
    );


    Ok(())

}