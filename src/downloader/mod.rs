use std::path::PathBuf;

use crate::format_hash;
use crate::Error;
use crate::Template;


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

    pub async fn ensure_files(&self, base_dir: PathBuf, template: &Template) -> Result<PathBuf, Error> {

        let infohash = format_hash!("{}-{}-{}", template.provider, template.download.unwrap(), template.source);

        if !base_dir.exists() {
            std::fs::create_dir_all(&base_dir)?;
        }

        let weights = base_dir.join(format!("{}.gguf", infohash));
        if !weights.exists() {
            resumo::download(template.download.unwrap(), weights.clone(), resumo::DownloadOptions::tracing()).await?;
        }

        Ok(weights)

    }

}