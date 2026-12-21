use sawe::tokio;




#[tokio::main]
async fn main() -> anyhow::Result<()> {

    tracing_subscriber::fmt()
        .with_target(false)
        .with_timer(tracing_subscriber::fmt::time::uptime())
        .with_level(true)
        .with_max_level(tracing::Level::INFO)
        .init();

    let model_path = std::env::current_dir()?.join("temp").join("models");

    let engine = verbaflow::VerbaFlow::new(model_path, &verbaflow::Murasaki4b::default()).await?;

    println!(
        "All Languages Supported: {:?}",
        engine.list_all_as_string().await?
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


    Ok(())

}