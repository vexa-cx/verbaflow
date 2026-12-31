//! Translate locally, stream generated text, and identify the source language.

#[cfg(feature = "cache")]
mod cache;

mod detection;
mod downloader;
mod engine;
mod language;
#[macro_use]
mod macros;
mod output;
mod providers;
mod render;
mod streaming;
mod template;

#[cfg(feature = "cache")]
pub use cache::*;

pub use downloader::{ModelDownload, download_model};
pub use engine::Engine;
pub use futures_util::StreamExt;
pub use language::*;
pub use providers::{ParseProviderError, Provider};
pub use render::*;
pub use resumo::{
    DownloadOptions, DownloadReport, Downloader, Phase, Progress, ProgressUpdate, ProgressWriter,
    print_status, progress_channel,
};
pub use streaming::TranslationStream;
pub use template::*;

use llama_cpp_2::{LogOptions, send_logs_to_tracing};
use rig::{AgentRunner, message::Message as RigMessage};

use std::path::Path;












pub struct VerbaFlow {
    #[cfg(feature = "cache")]
    cache: Cache,

    engine: Engine,
}

impl VerbaFlow {
    pub async fn new(path: impl AsRef<Path>, provider: Provider) -> Result<Self, Error> {
        Self::with_options(path, provider, DownloadOptions::tracing()).await
    }

    pub async fn with_options(
        path: impl AsRef<Path>,
        provider: Provider,
        options: DownloadOptions,
    ) -> Result<Self, Error> {

        // disable llama.cpp logging
        send_logs_to_tracing(LogOptions::default().with_logs_enabled(false));

        Ok(Self {
            #[cfg(feature = "cache")]
            cache: Cache::new(),

            engine: Engine::with_options(path, provider, options).await?,
        })
    }

    pub fn list(&self) -> &'static [Language] {
        languages!(self.engine.provider.template().languages)
    }

    pub fn list_raw(&self) -> &'static [&'static str] {
        self.engine.provider.template().languages
    }

    #[cfg(feature = "cache")]
    /// The compressed translation cache shared by both translation methods.
    pub fn cache(&self) -> &Cache {
        &self.cache
    }

    #[cfg(feature = "cache")]
    /// Configure expiration or persistence, or compact the translation cache.
    pub fn cache_mut(&mut self) -> &mut Cache {
        &mut self.cache
    }

    /// Translate the entire input. Pass "auto" to detect the source language.
    pub async fn translate(
        &self,
        text: &str,
        source_language: &str,
        target_language: &str,
    ) -> Result<String, Error> {
        match self
            .translation(text, source_language, target_language)
            .await?
        {
            Translation::Cached(text) => Ok(text),
            Translation::Generate { key, prompt } => {
                let output = output::clean(&self.run_prompt(prompt)?.await?.output())?;
                self.cache.add(key, &output)?;
                Ok(output)
            }
        }
    }

    /// Stream generated text fragments, preserving whitespace between fragments.
    /// Pass "auto" to detect the source before streaming starts. Request errors
    /// are returned here and generation errors are delivered through the stream.
    /// A cache hit yields one fragment. Drain the stream to cache a fresh result.
    pub async fn translate_stream(
        &self,
        text: &str,
        source_language: &str,
        target_language: &str,
    ) -> Result<TranslationStream<'_>, Error> {
        match self
            .translation(text, source_language, target_language)
            .await?
        {
            #[cfg(feature = "cache")]
            Translation::Cached(text) => Ok(futures_util::stream::iter([Ok(text)]).boxed()),

            Translation::Generate { key, prompt } => {
                let events = self.run_prompt(prompt)?.stream();
                Ok(streaming::text_only(events, &self.cache, key))
            }
        }
    }

    async fn translation(
        &self,
        text: &str,
        source_language: &str,
        target_language: &str,
    ) -> Result<Translation, Error> {
        let provider = self.engine.provider;
        let mut request = Request {
            source_language,
            target_language,
            input_text: text,
        };
        validate_translation(request)?;
        if source_language.trim().eq_ignore_ascii_case("auto") {
            // Validate the target before spending a model call on detection.
            render::check(request)?;
            let language = self
                .detect_language(text)
                .await?
                .ok_or(Error::UndeterminedLanguage)?;
            request.source_language = detection::source_label(provider, language)?;
        }
        let key = translation_key(provider, request)?;

        #[cfg(feature = "cache")]
        {
            let mut stored = Vec::new();
            if self.cache.read_into(&key, &mut stored)? {
                // Older caches may contain literal reasoning tags. Never replay
                // them or reuse an answer that contained only a thinking block.
                let stored = String::from_utf8(stored)?;
                if let Ok(clean) = output::clean(&stored) {
                    return Ok(Translation::Cached(clean));
                }
            }
        }

        let prompt = provider.render(Variant::Default, request)?;
        Ok(Translation::Generate { key, prompt })
    }

    fn run_prompt(&self, prompt: Prompt) -> Result<AgentRunner, Error> {
        let (message, history) = prompt_messages(prompt)?;
        Ok(self.engine.agent.prompt(message).history(history))
    }
}

enum Translation {
    #[cfg(feature = "cache")]
    Cached(String),

    Generate { key: Vec<u8>, prompt: Prompt },
}

fn translation_key(provider: Provider, request: Request<'_>) -> Result<Vec<u8>, Error> {
    // Separate providers in persistent caches and keep hyphens in text and locales unambiguous.
    Ok(serde_json::to_vec(&(
        provider.name(),
        request.input_text,
        request.source_language,
        request.target_language,
    ))?)
}

fn validate_translation(request: Request<'_>) -> Result<(), Error> {
    for (field, value) in [
        ("text", request.input_text),
        ("source language", request.source_language),
        ("target language", request.target_language),
    ] {
        if value.trim().is_empty() {
            return Err(Error::TranslateError(format!("{field} is empty")));
        }
    }
    Ok(())
}

fn prompt_messages(prompt: Prompt) -> Result<(RigMessage, Vec<RigMessage>), Error> {
    let messages = match prompt {
        Prompt::Raw(prompt) => return Ok((RigMessage::user(prompt), Vec::new())),
        Prompt::Chat(messages) => messages,
    };
    let mut history = Vec::with_capacity(messages.len());
    for message in messages {
        let ChatContent::Text(content) = message.content else {
            return Err(Error::TranslateError(
                "structured chat parts require a compatible external backend".into(),
            ));
        };
        history.push(match message.role {
            Role::System => RigMessage::system(content),
            Role::User => RigMessage::user(content),
        });
    }
    let message = history
        .pop()
        .ok_or_else(|| Error::TranslateError("empty chat prompt".into()))?;
    Ok((message, history))
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Fmt(#[from] std::fmt::Error),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    FromUtf8Error(#[from] std::string::FromUtf8Error),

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

    #[error("could not identify the source language. Please supply it explicitly")]
    UndeterminedLanguage,

    #[error("failed to download `{0}`.")]
    FailedToDownload(String),
}
