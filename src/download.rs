use std::{io::Write, path::Path};

use reqwest::Client;

use crate::Error;

async fn client() -> Result<Client, Error> {
    Ok(Client::builder()
        .user_agent(concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION")))
        .build()?)
}




pub fn file_is_present(path: &Path) -> bool {
    std::fs::metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0)
}



pub async fn downloader(url: &str, destination: impl AsRef<Path>) -> Result<(), Error> {

    if !destination.as_ref().parent().unwrap().exists() {
        std::fs::create_dir_all(destination.as_ref().parent().unwrap())?;
    }

    tracing::debug!("{}", url);

    match file_is_present(&destination.as_ref()) {
        true => Ok(()),
        false => {
            let mut response = client().await?.get(url).send().await?;
            
            let mut current = 0_u64;
            let expected_size = response.content_length();

            let mut temp_file = std::fs::File::create(&destination)?;

            while let Some(chunk) = response.chunk().await? {
                temp_file.write_all(&chunk)?;
                current += chunk.len() as u64;
                if let Some(size) = expected_size {
                    tracing::info!("downloading '{}' {:.2}%", destination.as_ref().to_str().unwrap(), current / size * 100);
                }
            }

            temp_file.flush()?;
            drop(temp_file);

            Ok(())
        },
    }
}