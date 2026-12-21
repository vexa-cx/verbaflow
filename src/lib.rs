mod cache;
mod engine;
mod models;

pub use engine::Engine;


use std::path::Path;

pub use engine::*;






pub struct VerbaFlow {
    engine: Engine,
}

impl VerbaFlow {
    
    pub async fn new(path: impl AsRef<Path>, models: &dyn Models) -> Result<Self, Error> {
        Ok(Self {
            engine: Engine::new(path, models).await?,
        })
    }

    pub async fn list_all(&self) -> Result<Vec<String>, Error> {
        let response = self.engine.agent.prompt(&engine::Prompter::list_all()).await?;
        Ok(serde_json::from_str(response.output().trim())?)
    }

    pub async fn list_all_as_string(&self) -> Result<String, Error> {
        let response = self.engine.agent.prompt(&engine::Prompter::list_all()).await?;
        Ok(response.output().trim().to_owned())
    }

    pub async fn translate(
        &self,
        text: &str,
        source_language: &str,
        target_language: &str,
    ) -> Result<String, Error> {
        if text.trim().is_empty() {
            return Err(Error::TranslateError("text is empty. nothing to translate.".into()))
        }

        if source_language.trim().is_empty() {
            return Err(Error::TranslateError("source language is empty".into()))
        }

        if target_language.trim().is_empty() {
            return Err(Error::TranslateError("target language is empty.".into()))
        }

        let response = self
            .engine
            .agent
            .prompt(&engine::Prompter::translate_template(source_language, target_language, text))
            .await?;

        Ok(response.output().trim().to_owned())
    }

}




#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Fmt(#[from] std::fmt::Error),

    #[error(transparent)]
    Io(#[from] std::io::Error),
    
    #[error(transparent)]
    UrlError(#[from] url::ParseError),
    
    #[error(transparent)]
    ResumoError(#[from] resumo::Error),
    
    #[error(transparent)]
    ReqwestError(#[from] reqwest::Error),
    
    #[error(transparent)]
    SerdeJsonError(#[from] serde_json::Error),
    
    #[error(transparent)]
    LoadError(#[from] rig_llama_cpp::LoadError),
    
    #[error(transparent)]
    PromptError(#[from] rig::run::PromptError),
    
    #[error(transparent)]
    JoinError(#[from] sawe::tokio::task::JoinError),
    
    #[error("{0}")]
    TranslateError(String),
    
    #[error("failed to download `{0}`.")]
    FailedToDownload(String),
}