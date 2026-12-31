use std::path::Path;
use std::path::PathBuf;

use resumo::DownloadOptions;
use resumo::DownloadReport;
use resumo::Downloader;

use crate::format_hash;
use crate::Error;
use crate::Provider;
use crate::Template;


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelDownload {

    pub path: PathBuf,

    pub report: DownloadReport,

}

pub async fn download_model(base_dir: impl AsRef<Path>, provider: Provider, downloader: &Downloader, options: DownloadOptions) -> Result<ModelDownload, Error> {

    ModelFiles::new()
        .ensure_files(base_dir.as_ref(), provider.template(), downloader, options)
        .await

}


pub struct ModelFiles {
    
    #[allow(unused)]
    pub temperature: f32,

    #[allow(unused)]
    pub context_size: u32,

    #[allow(unused)]
    pub max_output_tokens: u64,
    
    
    #[allow(unused)]
    pub top_p: f32,
    
    #[allow(unused)]
    pub top_k: Option<u32>,
    
    #[allow(unused)]
    pub repetition_penalty: Option<f32>,

}

impl ModelFiles {

    pub fn new() -> Self {
        Self {
            context_size: 4_096,
            max_output_tokens: 1_024,
            temperature: 0.0,
            top_p: 1.0,
            top_k: None,
            repetition_penalty: None,
        }
    }

    pub async fn ensure_files(&self, base_dir: &Path, template: &Template, downloader: &Downloader, options: DownloadOptions) -> Result<ModelDownload, Error> {

        let url = template.download.ok_or_else(|| Error::FailedToDownload(template.provider.to_string()))?;

        let infohash = format_hash!("{}-{}-{}", template.provider, url, template.source);

        std::fs::create_dir_all(base_dir)?;

        let path = base_dir.join(format!("{}.gguf", infohash));

        let report = downloader.download_with(url, &path, options).await?;

        Ok(ModelDownload { path, report })

    }

}