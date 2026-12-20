mod cache;
mod download;
mod engine;
mod models;

pub use engine::Engine;


use std::path::PathBuf;



pub struct Options {
    pub cache_path: PathBuf,
    pub model_path: PathBuf,
}

impl Options {
    
    pub fn default() -> Self {
        let cwd = {
            std::env::current_dir().unwrap()
        };
        Self {
            cache_path: cwd.join("cache"),
            model_path: cwd.join("models"),
        }
    }

}





pub struct VerbaFlow {
    engine: Engine,
    options: Options,
}

impl VerbaFlow {
    
    pub fn new(options: Option<Options>) -> Self {
        Self {
            engine: Engine::new(),
            options: options.unwrap_or(Options::default()),
        }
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
    ReqwestError(#[from] reqwest::Error),
    
    #[error(transparent)]
    SerdeJsonError(#[from] serde_json::Error),
}