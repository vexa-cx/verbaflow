use std::path::Path;

use crate::Error;
pub use crate::models::{ModelFiles, Models};
pub use crate::models::providers::*;

use rig::{
    agent::Agent,
    prelude::*,
};

use rig_llama_cpp::{Client, FitParams};


pub struct Prompter;

impl Prompter {
    
    pub fn translate_system() -> String {
        include_str!("../prompts/system/default.md").to_string()
    }
    
    pub fn detect_system() -> String {
        include_str!("../prompts/detection/text-detection.md").to_string()
    }
    
    pub fn list_all() -> String {
        include_str!("../prompts/detection/list-languages.md").to_string()
    }
    
    pub fn detect_template(text: &str) -> String {
        include_str!("../prompts/template/detect.tpl")
            .replace("[TEXT]", text)
    }
    
    pub fn translate_template(source_lang: &str, target_lang: &str, text: &str) -> String {
        include_str!("../prompts/template/translate.tpl")
            .replace("[SOURCE_LANG]", source_lang)
            .replace("[TARGET_LANG]", target_lang)
            .replace("[TEXT]", text)
    }

}

pub struct Engine {
    _client: Client,
    pub agent: Agent,
}

impl Engine {

    pub async fn new(base_dir: impl AsRef<Path>, models: &dyn Models) -> Result<Self, Error> {
        let files = ModelFiles::new();

        let weights = files.ensure_files(base_dir.as_ref().to_path_buf(), models).await?;

        let ctx_size = files.get_context_size();
        let max_output = files.get_max_output_tokens();

        let client = sawe::tokio::task::spawn_blocking(move || -> Result<Client, Error> {
            Ok(Client::builder(weights.display().to_string())
                .n_ctx(ctx_size)
                .fit(FitParams::default().with_n_ctx_min(ctx_size))
                .build()?)
        }).await??;

        let agent = AgentBuilder::new(client.completion_model("local"))
            .preamble(Prompter::translate_system())
            .temperature(0.0)
            .max_tokens(max_output)
            .build();

        Ok(Self {
            agent,
            _client: client,
        })
    }

}