pub mod providers;

use std::path::PathBuf;

use crate::Error;





pub trait Models {
    fn name(&self) -> &'static str;

    fn model_path(&self) -> &'static str;

    fn weights_url(&self) -> &'static str;
}




pub struct ModelFiles {
    context_size: u32,
    max_output_tokens: u64,
}

impl ModelFiles {

    pub fn new() -> Self {
        Self {
            context_size: 4_096,
            max_output_tokens: 1_024,
        }
    }

    pub fn get_context_size(&self) -> u32 {
        self.context_size
    }

    pub fn set_context_size(&mut self, value: u32) {
        self.context_size = value;
    }

    pub fn get_max_output_tokens(&self) -> u64 {
        self.max_output_tokens
    }

    pub fn set_max_output_tokens(&mut self, value: u64) {
        self.max_output_tokens = value;
    }

    pub async fn ensure_files(&self, base_dir: PathBuf, provider: &dyn Models) -> Result<PathBuf, Error> {

        let base_dir = base_dir.join(provider.model_path());

        if !base_dir.exists() {
            std::fs::create_dir_all(&base_dir)?;
        }

        let weights = base_dir.join(provider.name());
        if !weights.exists() {
            resumo::download(provider.weights_url(), weights.clone(), resumo::DownloadOptions::tracing()).await?;
        }

        Ok(weights)

    }

}