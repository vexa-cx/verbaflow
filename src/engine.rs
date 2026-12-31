use std::path::Path;

use crate::DownloadOptions;
use crate::Downloader;
use crate::Error;
use crate::Params;
use crate::downloader::ModelFiles;

use crate::providers::Provider;

use rig::{agent::Agent, prelude::*};

use rig_llama_cpp::{Client, FitParams};

pub struct Engine {
    _client: Client,
    pub agent: Agent,
    pub provider: Provider,
}

impl Engine {
    pub async fn new(base_dir: impl AsRef<Path>, provider: Provider) -> Result<Self, Error> {
        Self::with_options(base_dir, provider, DownloadOptions::tracing()).await
    }

    pub async fn with_options(base_dir: impl AsRef<Path>, provider: Provider, options: DownloadOptions) -> Result<Self, Error> {
        let files = ModelFiles::new();

        let template = provider.template();

        let weights = files
            .ensure_files(base_dir.as_ref(), template, &Downloader::new()?, options)
            .await?
            .path;

        let mut params = template.params.unwrap_or(Params {
            temperature: files.temperature,
            top_p: Some(files.top_p),
            top_k: files.top_k,
            repetition_penalty: files.repetition_penalty,
            context_size: files.context_size,
            max_output_tokens: files.max_output_tokens,
        });

        // A zero in the registry means the limit was not specified.
        if params.context_size == 0 {
            params.context_size = files.context_size;
        }
        if params.max_output_tokens == 0 {
            params.max_output_tokens = files.max_output_tokens;
        }

        let client = sawe::tokio::task::spawn_blocking(move || -> Result<Client, Error> {
            Ok(Client::builder(weights.display().to_string())
                .n_ctx(params.context_size)
                .fit(FitParams::default().with_n_ctx_min(params.context_size))
                .build()?)
        })
        .await??;

        let builder = AgentBuilder::new(client.completion_model("local"))
            .name("default-translator")
            .temperature(params.temperature as f64)
            .max_tokens(params.max_output_tokens)
            .top_p(params.top_p.unwrap_or(files.top_p) as f64);
        let agent = match template.enable_thinking {
            Some(false) => builder.reasoning(rig::completion::Reasoning::Off),
            Some(true) => builder.additional_params(serde_json::json!({"thinking": true})),
            None => builder,
        }
        .build();

        Ok(Self {
            agent,
            provider,
            _client: client,
        })
    }

    pub fn translate(&self) -> String {
        "".to_string()
    }
}
