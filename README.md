<div align="center">

# VerbaFlow

***Local AI-powered machine translation for Rust.***

### ***Break language barriers. Keep your data local.***

Translate across languages, entirely on your own hardware. VerbaFlow brings seamless, offline AI translation to Rust with local LLMs and GPU acceleration.

[![Rust](https://img.shields.io/badge/Rust-2024-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue?style=for-the-badge)](https://github.com/vexa-cx/verbaflow)
[![Built with llama.cpp](https://img.shields.io/badge/inference-llama.cpp-8A2BE2?style=for-the-badge)](https://github.com/ggml-org/llama.cpp)

[![Crates.io](https://img.shields.io/crates/v/verbaflow?style=for-the-badge)](https://crates.io/crates/verbaflow)
[![Documentation](https://img.shields.io/docsrs/verbaflow?style=for-the-badge)](https://docs.rs/verbaflow)
[![Deps.rs Repository Dependencies](https://img.shields.io/deps-rs/repo/github/vexa-cx/verbaflow?style=for-the-badge)](https://deps.rs/crate/verbaflow/latest)

</div>

---

## Features

- 🌍 Multilingual machine translation
- 🔒 Private, local inference
- 📦 Automatic model downloads with resume, parallel connections and progress
- ⚡ Asynchronous translation with streaming output
- 🔎 Local source language detection
- 💾 Compressed translation cache with optional file persistence and expiration
- 🚀 CUDA, Vulkan, Metal and ROCm support
- 🧩 Custom GGUF model support

## Install

```toml
[dependencies]
verbaflow = { version = "0.1", default-features = false, features = ["cache"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Building needs a C/C++ toolchain, CMake and libclang. Models download on first use.

## Library

### Translate

```rust
use verbaflow::{Provider, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let translator = VerbaFlow::new("./models", Provider::Lfm25350m).await?;

    let text = translator.translate("Good morning!", "English", "German").await?;
    println!("{text}");
    Ok(())
}
```

Reuse the `VerbaFlow` instance so the model loads only once.

### Translate many texts into many languages

```rust
use verbaflow::{Language, Provider, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let translator = VerbaFlow::new("./models", Provider::Lfm25350m).await?;

    for text in ["Open the door.", "Where is the station?"] {
        for target in [Language::German, Language::French, Language::Spanish] {
            let out = translator.translate(text, "English", target.name()).await?;
            println!("{target}: {out}");
        }
    }
    Ok(())
}
```

### Stream

Pass `"auto"` to detect the source language.

```rust
use std::io::Write;
use verbaflow::{Provider, StreamExt, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let translator = VerbaFlow::new("./models", Provider::Lfm25350m).await?;

    let mut stream = translator
        .translate_stream("Bonjour tout le monde !", "auto", "English")
        .await?;

    while let Some(chunk) = stream.next().await {
        print!("{}", chunk?);
        std::io::stdout().flush()?;
    }
    println!();
    Ok(())
}
```

A fresh stream is cached only if you read it to the end.

### Detect a language

Detection asks the loaded model. It returns `None` if the model can’t tell or has no detection prompt.

```rust
use verbaflow::{Provider, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let translator = VerbaFlow::new("./models", Provider::Lfm25350m).await?;
    match translator.detect_language("Hola, ¿qué tal?").await? {
        Some(language) => println!("{language} ({})", language.code()),
        None => println!("undetermined"),
    }
    Ok(())
}
```

### Downloads

Models download on first use through [resumo](https://crates.io/crates/resumo). An interrupted download continues where it stopped.

`VerbaFlow::new` and `Engine::new` report progress as `tracing` events. Use `with_options` to change that:

```rust
use std::time::Duration;
use verbaflow::{DownloadOptions, Provider, VerbaFlow, print_status};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let options = DownloadOptions {
        concurrency: 4,
        retries: 6,
        stall_timeout: Duration::from_secs(45),
        ..DownloadOptions::status(|status| print_status(&status))
    };

    let translator = VerbaFlow::with_options("./models", Provider::Lfm25350m, options).await?;
    println!("{}", translator.translate("Hello!", "English", "German").await?);
    Ok(())
}
```

Download a model without loading it:

```rust
use verbaflow::{DownloadOptions, Downloader, Provider, download_model};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let downloader = Downloader::new()?;

    for provider in [Provider::Lfm25350m, Provider::Qwen3508b] {
        let model = download_model("./models", provider, &downloader, DownloadOptions::default()).await?;
        println!("{} ({} bytes)", model.path.display(), model.report.bytes);
    }
    Ok(())
}
```

`Downloader::with_client` takes your own `reqwest::Client`. `progress_channel` with `DownloadOptions::channel` sends updates to your own UI. `ProgressWriter` keeps `tracing` progress on one terminal line.

### Cache

Translations are cached in memory by default.

```rust
use std::time::Duration;
use verbaflow::{Provider, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let mut translator = VerbaFlow::new("./models", Provider::Lfm25350m).await?;
    translator.cache_mut().set_persistent("translations.cache")?;
    translator.cache_mut().set_ttl(Some(Duration::from_secs(3600)));

    translator.translate("Hello!", "English", "German").await?; // generated
    translator.translate("Hello!", "English", "German").await?; // cached

    println!("{:?}", translator.cache().stats());
    translator.cache().sync()?;
    Ok(())
}
```

`Cache` also works on its own:

```rust
use std::time::Duration;
use verbaflow::Cache;

fn main() -> std::io::Result<()> {
    let mut cache = Cache::new();
    cache.add("greeting", "Hallo")?;
    cache.add_with_ttl("temporary", "bye", Some(Duration::from_secs(60)))?;

    assert_eq!(cache.get("greeting").as_deref(), Some(&b"Hallo"[..]));
    assert_eq!(cache.find("greeting"), Some(&b"Hallo"[..]));

    let mut buffer = Vec::new();
    assert!(cache.read_into("greeting", &mut buffer)?);

    assert!(cache.remove("greeting")?);
    cache.purge_expired();
    cache.compact()?;
    Ok(())
}
```

### Languages

```rust
use verbaflow::{languages, Language};

const CODES: &[&str] = &["en", "de"];
const FIXED: &[Language] = languages!(const CODES);

fn main() -> Result<(), verbaflow::ParseLanguageError> {
    let german: Language = "deu_Latn".parse()?;
    assert_eq!(german.code(), "de");
    assert_eq!(german.name(), "German");
    assert_eq!(german.flores_code(), Some("deu_Latn"));
    assert_eq!(Language::parse_from("German"), Some(german));

    let brazil = Language::try_from("pt_BR")?;
    assert_eq!(brazil.base(), Language::Portuguese);
    assert_eq!(brazil.iso_639_1(), Some("pt"));

    let pair = Language::parse_pair("ja -> zh");
    assert_eq!(pair, Some((Language::Japanese, Language::Chinese)));
    assert!(Language::ChineseTraditional.is_chinese());

    assert_eq!(Language::from_codes(CODES), FIXED);
    assert_eq!(Language::try_from_codes(CODES)?, FIXED);
    println!("{} languages", Language::ALL.len());
    Ok(())
}
```

A loaded translator lists its model's languages with `list()` (typed) or `list_raw()` (codes).

### Providers

[All supported models](SUPPORTED_MODELS.md). None of this loads a model:

```rust
use verbaflow::{Params, Provider};

fn main() -> Result<(), verbaflow::ParseProviderError> {
    let provider: Provider = "eurollm9b".parse()?;
    let template = provider.template();

    println!("{}: {}", provider.name(), template.model);
    println!("Download: {:?}", provider.download());
    println!("Languages: {:?}", template.languages);

    let params = provider.params().unwrap_or(Params::DEFAULT);
    println!("Context: {}", params.context_size);

    for provider in Provider::ALL {
        println!("{}", provider.name());
    }
    Ok(())
}
```

> Only load providers where `download()` returns `Some`. Loading one without a download returns `Error::FailedToDownload`.

### Render a prompt for your own backend

```rust
use verbaflow::{ChatContent, Prompt, Provider, RenderError, Request, Variant};

fn main() -> Result<(), RenderError> {
    let request = Request {
        source_language: "English",
        target_language: "German",
        input_text: "Good morning!",
    };

    match Provider::Lfm25350m.render(Variant::Default, request)? {
        Prompt::Raw(text) => println!("{text}"),
        Prompt::Chat(messages) => {
            for message in messages {
                match message.content {
                    ChatContent::Text(text) => println!("{:?}: {text}", message.role),
                    ChatContent::Parts(parts) => {
                        for part in parts {
                            println!("{:?}: {}", message.role, part.text);
                        }
                    }
                }
            }
        }
    }

    let detection = Provider::Lfm25350m.render_detect("Good morning!")?;
    println!("Has detection prompt: {}", detection.is_some());
    Ok(())
}
```

### Templates

```rust
use verbaflow::{system, template, user, Params, Template};

const MY_TEMPLATE: Template = template! {
    provider: "MyTranslator",
    model: "My local model",
    languages: &["en", "de"],
    messages: &[
        system("Return only the translation."),
        user("Translate into [TARGET_LANGUAGE]:\n[INPUT_TEXT]"),
    ],
    params: Some(Params::DEFAULT
        .with_context_size(2048)
        .with_max_output_tokens(256)
        .with_temperature(0.2)),
};

fn main() {
    assert_eq!(MY_TEMPLATE.messages.len(), 2);
}
```

Templates are plain data. `VerbaFlow` itself loads only built-in providers.

### Use the Rig agent directly

```rust
use verbaflow::{Engine, Provider};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let engine = Engine::new("./models", Provider::Lfm25350m).await?;
    println!("Loaded {}", engine.provider.name());
    let _agent = &engine.agent; // rig::agent::Agent
    Ok(())
}
```

### Errors

```rust
use verbaflow::{Error, Provider, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let translator = VerbaFlow::new("./models", Provider::Lfm25350m).await?;

    match translator.translate("Hello!", "auto", "German").await {
        Ok(text) => println!("{text}"),
        Err(Error::UndeterminedLanguage) => eprintln!("Pass the source language"),
        Err(Error::TranslateError(reason)) => eprintln!("{reason}"),
        Err(Error::RenderError(error)) => eprintln!("{error}"),
        Err(other) => return Err(other),
    }
    Ok(())
}
```

## CLI

The binary lives in [`bin/main.rs`](bin/main.rs).

```bash
cargo install --git https://github.com/vexa-cx/verbaflow
# or from a checkout
cargo install --path .
```

Prebuilt archives are on [GitHub Releases](https://github.com/vexa-cx/verbaflow/releases).

```bash
# Detect the source, translate into German
verbaflow --to German "Bonjour tout le monde !"

# Set both languages
verbaflow --from English --to French "Good morning!"

# No --to: uses your system locale
verbaflow "Hola mundo"

# Stream the output
verbaflow --stream --to English "Guten Morgen, wie geht es dir?"

# Choose a model
verbaflow --provider Lfm25350m --to Spanish "See you tomorrow."

# Keep translations between runs
verbaflow --cache --to German "Hello!"

# Choose where models and cache are stored (default: ./temp)
verbaflow --cwd ~/.verbaflow --cache --to German "Hello!"

# Print the language code (loads the model)
verbaflow --detect "Bonjour tout le monde !"

# Only download a model
verbaflow --provider Lfm25350m --download

# Tune the download
verbaflow --connections 4 --retries 8 --stall-timeout 60 --sync-interval 64 --to German "Hello!"

# Hide the progress bar
verbaflow --quiet --to German "Hello!"

# Show logs
RUST_LOG=info verbaflow --logs --to French "Good morning!"

# List models (use alone)
verbaflow --supported-models
verbaflow --models

# List languages of the default model (use alone)
verbaflow --list
```

Use it in scripts:

```bash
# Translate a file line by line (loads the model once per line)
while IFS= read -r line; do
  verbaflow --from English --to German --cache "$line" < /dev/null
done < input.txt > output.txt

# Translate command output
verbaflow --to German "$(git log -1 --pretty=%s)"
```

From a checkout, replace `verbaflow` with `cargo run --release --`.

## GPU

| Feature | Backend |
| --- | --- |
| `gpu-cuda` | NVIDIA |
| `gpu-metal` | Apple |
| `gpu-vulkan` | Vulkan |
| `gpu-rocm` | AMD |
| `openmp` | CPU parallelism |

```bash
cargo add verbaflow --git https://github.com/vexa-cx/verbaflow --features gpu-cuda
cargo install --git https://github.com/vexa-cx/verbaflow --features gpu-vulkan
```

## License

MIT OR Apache-2.0. Model weights have their own licenses.

---

<div align="center">

Made for multilingual applications with Rust.

</div>