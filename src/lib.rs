mod cache;
mod downloader;
mod engine;




mod language;
pub use language::*;

#[macro_use]
mod macros;
#[allow(unused)]
pub use macros::*;

mod providers;
pub use providers::Provider;

mod render;
pub use render::*;

mod template;
use rig::message::Message as RigMessage;
pub use template::*;




pub use engine::Engine;


use std::path::Path;






pub struct VerbaFlow {
    engine: Engine,
}

impl VerbaFlow {
    
    pub async fn new(path: impl AsRef<Path>, provider: Provider) -> Result<Self, Error> {
        Ok(Self {
            engine: Engine::new(path, provider).await?,
        })
    }

    pub fn list(&self) -> &'static [Language] {
        languages!(self.engine.provider.template().languages)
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

        let prompt = self.engine.provider.render(
            Variant::Default,
            Request{ source_language, target_language, input_text: text }
        )?;

        let response = match prompt {
            Prompt::Chat(messages) => {

                let mut history: Vec<RigMessage> = vec![];

                for message in messages {

                    let ChatContent::Text(content) = message.content else {
                        return Err(Error::TranslateError("structured content: use transformers (see EXAMPLES.md)".into()));
                    };

                    match message.role {
                        Role::System => history.push(RigMessage::system(content)),
                        Role::User => history.push(RigMessage::user(content)),
                    }

                }

                let message = history.pop().unwrap();

                self.engine.agent
                    .chat(message, &mut history)
                    .await?

            }
            
            Prompt::Raw(prompt) => {
                self.engine.agent
                    .prompt(prompt)
                    .await?
            }

            Prompt::Seq2Seq(_) => return Err(Error::TranslateError("seq2seq model: use transformers (see EXAMPLES.md)".into())),

        };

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

    
    
    #[error(transparent)]
    RenderError(#[from] RenderError),


    
    #[error("{0}")]
    TranslateError(String),
    
    #[error("failed to download `{0}`.")]
    FailedToDownload(String),
}