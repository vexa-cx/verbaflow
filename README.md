<div align="center">

# VerbaFlow

***Local AI-powered machine translation for Rust.***

### ***Break language barriers. Keep your data local.***

Translate across languages, entirely on your own hardware. VerbaFlow brings seamless, offline AI translation to Rust with local LLMs and GPU acceleration.

[![Rust](https://img.shields.io/badge/Rust-2021-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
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
- 📦 Automatic model downloads
- ⚡ Asynchronous Rust API
- 🚀 CUDA, Vulkan, Metal and ROCm support
- 🧩 Custom GGUF model support

## Quick start

Translate text locally with [VerbaFlow 0.1.1](https://crates.io/crates/verbaflow/0.1.1). This example downloads the [LFM2.5 350M GGUF](https://huggingface.co/LiquidAI/LFM2.5-350M-GGUF) on first use (about 229 MB), then reuses the loaded model for two translations.

### 1. Create a project

```bash
cargo new local-translator
cd local-translator
```

Add these entries under the existing `[dependencies]` heading in `Cargo.toml`. The exact version pin keeps the examples on 0.1.1.

```toml
verbaflow = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The default build uses local CPU inference. Have a C/C++ toolchain and CMake available for the native llama.cpp build. See [hardware options](#hardware-options) for GPU builds.

### 2. Replace `src/main.rs`

```rust
use verbaflow::{Language, Provider, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let translator = VerbaFlow::new("./models", Provider::Lfm25350m).await?;
    let languages: &'static [Language] = translator.list();

    for target in [Language::German, Language::French] {
        if languages.contains(&target) {
            let text = translator
                .translate("The library opens at nine.", "English", target.name())
                .await?;
            println!("{target}: {text}");
        }
    }
    Ok(())
}
```

### 3. Run it

```bash
cargo run --release
```

The first run needs internet access and enough disk space for the weights. Later runs reuse the cached file. Keep the same `VerbaFlow` instance alive to avoid reloading the model between requests.

> **Upgrading from 0.1.0?** Pass a provider by value, such as `Provider::Gemma31bIt`. The constructor no longer takes a borrowed model object. Use `translator.list()` for template metadata. It returns `&'static [Language]` without generating a response.

## Choose a model

[Browse the model directory](SUPPORTED_MODELS.md) for download sizes, language coverage, memory estimates and CPU samples. The [0.1.1 registry](https://docs.rs/crate/verbaflow/0.1.1/source/src/providers.rs) contains 77 templates. A template can describe a model even when the high-level translator cannot run it.

| Task | Provider | Source and target arguments |
| --- | --- | --- |
| Small multilingual CPU model | `Provider::Lfm25350m` | `"English"`, `"German"` |
| Multilingual instruction model | `Provider::Gemma31bIt` | `"English"`, `"Spanish"` |
| English ↔ Japanese | `Provider::Lfm2350mEnJpMt` | `"Japanese"`, `"English"` |
| Japanese → Chinese only | `Provider::Murasaki4b` | `"Japanese"`, `"Chinese"` |
| PLaMo raw prompt | `Provider::Plamo308b` | `"ja"`, `"en"` |

### Inspect providers before downloading

This standalone program needs no model files. It looks up a provider by its exact Rust name, prints the download URL and lists configured languages.

```rust
use verbaflow::{Language, Provider};

fn main() -> Result<(), verbaflow::ParseLanguageError> {
    let requested = std::env::args().nth(1).unwrap_or_else(|| "Lfm25350m".into());
    let Some(provider) = Provider::ALL.iter().copied().find(|p| p.name() == requested) else {
        eprintln!("Unknown provider: {requested}");
        return Ok(());
    };

    let t = provider.template();
    println!("{} ({})", t.model, provider.name());
    println!("Source: {}", t.source);
    println!("Weights: {}", provider.download().unwrap_or("No GGUF listed"));
    println!("Prompt format: {}", t.format);
    println!("Arguments: {:?}", t.placeholders);
    println!("Restrictions: {:?} / {:?}", t.languages_note, t.license_note);
    for lang in Language::try_from_codes(t.languages)? {
        println!("{} ({})", lang.name(), lang.code());
    }
    Ok(())
}
```

Run it with `cargo run --release -- Gemma31bIt`. To print every ID, use `for p in Provider::ALL { println!("{}", p.name()); }` inside `main`.

**Before loading a model**, check its prompt type as well as its download URL.

| Provider or prompt | Behavior in 0.1.1 |
| --- | --- |
| Plain-text chat or raw prompt | `VerbaFlow::translate` sends the default prompt to the local agent. The backend must support the model architecture. |
| TranslateGemma | Rendering produces structured chat parts. Use a compatible external backend. The high-level translator rejects these parts. |
| MADLAD-400 and NLLB | Rendering produces sequence-to-sequence input. Use a compatible encoder–decoder backend. |
| `Provider::Nllb600m` | No download URL. Calling `new` can panic because the downloader unwraps the missing URL. Inspect or render this provider without loading it. |

## Translation and languages

### Translate with typed language values

Use this helper with the quick-start translator. It checks the configured language list and passes English names to the prompt.

```rust
use verbaflow::{Error, Language, VerbaFlow};

async fn translate_named(
    translator: &VerbaFlow,
    text: &str,
    from: Language,
    to: Language,
) -> Result<String, Error> {
    let listed = translator.list();
    if !listed.contains(&from) || !listed.contains(&to) {
        return Err(Error::TranslateError(format!("Unlisted language: {from} → {to}")));
    }
    translator.translate(text, from.name(), to.name()).await
}
```

Call it inside the async `main` with `translate_named(&translator, "Good morning!", Language::English, Language::German).await?`.

The list can be partial or empty. Two listed languages do not guarantee both directions. The engine inserts source and target strings exactly as supplied. Check `provider.template().placeholders` before choosing names, codes or localized labels.

### Parse codes, names and language pairs

```rust
use verbaflow::{Language, Provider};

fn main() -> Result<(), verbaflow::ParseLanguageError> {
    let german: Language = "deu_Latn".parse()?;
    assert_eq!(Language::parse_from("German"), Some(german));
    assert_eq!(Language::try_from("DE")?, german);
    assert_eq!(german.code(), "de");
    assert_eq!(german.as_str(), "de");
    assert_eq!(german.name(), "German");
    assert_eq!(german.to_string(), "German");
    assert_eq!(german.flores_code(), Some("deu_Latn"));

    let brazil = Language::try_from("pt_BR")?;
    assert_eq!(brazil.base(), Language::Portuguese);
    assert_eq!(brazil.iso_639_1(), Some("pt"));
    let codes = Provider::RivaTranslate4b.template().languages;
    assert_eq!(brazil.provider_value(codes), Some("pt-br"));

    let pair = Language::parse_pair("ja -> zh");
    assert_eq!(pair, Some((Language::Japanese, Language::Chinese)));
    assert!(Language::ChineseTraditional.is_chinese());
    assert_eq!(Language::parse_from("und"), None);
    println!("{} registered language variants", Language::ALL.len());
    Ok(())
}
```

### Convert static lists

`languages!` needs `Language` in scope. Use the default form for a provider selected at runtime and the explicit `const` form for a fixed list.

```rust
use verbaflow::{languages, Language, Provider};

const CODES: &[&str] = &["en", "de"];
const FIXED: &[Language] = languages!(const CODES);

fn main() -> Result<(), verbaflow::ParseLanguageError> {
    let provider = Provider::Lfm25350m;
    let selected: &'static [Language] = languages!(provider.template().languages);
    assert!(selected.contains(&Language::German));
    assert_eq!(languages!(runtime CODES), FIXED);
    assert_eq!(Language::from_codes(CODES), FIXED);
    assert_eq!(Language::parse_array::<2>(CODES).as_slice(), FIXED);
    assert!(Language::try_from_codes(&["unknown"]).is_err());
    Ok(())
}
```

Runtime conversion caches each distinct static list for the process lifetime. The runtime macro and `from_codes` panic on unknown entries. Prefer `try_from_codes` for fallible lookup or `parse_from` for individual user inputs. The constant form requires one valid language per entry.

## Render prompts without inference

`Provider::render` builds a prompt without loading weights. Use it to inspect a template, choose an alternate variant or forward a request to another backend.

### Chat, raw text and sequence-to-sequence input

```rust
use verbaflow::{ChatContent, Prompt, Provider, RenderError, Request, Variant};

fn main() -> Result<(), RenderError> {
    for (provider, source, target) in [
        (Provider::Lfm25350m, "English", "German"),
        (Provider::Plamo308b, "en", "de"),
        (Provider::TranslateGemma4B, "en", "de"),
        (Provider::Madlad4003b, "en", "de"),
        (Provider::Nllb600m, "eng_Latn", "deu_Latn"),
    ] {
        let request = Request {
            source_language: source,
            target_language: target,
            input_text: "Good morning!",
        };
        println!("{}", provider.name());
        match provider.render(Variant::Default, request)? {
            Prompt::Chat(messages) => {
                for msg in messages {
                    match msg.content {
                        ChatContent::Text(text) => println!("{:?}: {text}", msg.role),
                        ChatContent::Parts(parts) => {
                            for part in parts {
                                println!("{} → {}: {}", part.source_lang_code,
                                         part.target_lang_code, part.text);
                            }
                        }
                    }
                }
            }
            Prompt::Raw(text) => println!("Completion: {text}"),
            Prompt::Seq2Seq(input) => println!("Encoder input: {input}"),
        }
    }
    Ok(())
}
```

The default renderer prefers chat messages, then raw text, then encoder input. For NLLB, configure the language IDs separately in your tokenizer and decoder.



## Advanced usage

### Inspect generation settings

```rust
use verbaflow::{Params, Provider};

fn main() {
    let provider = Provider::Gemma31bIt;
    let params = provider.params().unwrap_or(Params::DEFAULT);
    println!("Context: {}, output: {}", params.context_size, params.max_output_tokens);

    let local = params
        .with_context_size(4096)
        .with_max_output_tokens(512)
        .with_temperature(0.2)
        .with_top_p(Some(0.9))
        .with_top_k(Some(40))
        .with_repetition_penalty(Some(1.05));
    println!("Settings for my own backend: {local:?}");
}
```

The builder methods return a modified copy. Neither constructor accepts parameter overrides. The engine uses the provider's context size, output limit, temperature and top-p. When the entire parameter block is absent, its defaults include 4,096 context tokens and 1,024 output tokens. The engine does not forward top-k or repetition penalty in this release.

### Define a template

```rust
use verbaflow::{system, template, user, Params, Template};

const MY_TEMPLATE: Template = template! {
    provider: "MyTranslator",
    model: "My local model",
    languages: &["en", "de"],
    messages: &[
        system("Return only the translated text."),
        user("Translate into [TARGET_LANGUAGE]:\n[INPUT_TEXT]"),
    ],
    params: Some(Params::DEFAULT.with_context_size(2048).with_max_output_tokens(256)),
};

fn main() {
    assert_eq!(MY_TEMPLATE.messages.len(), 2);
    assert!(MY_TEMPLATE.download.is_none());
}
```

`template!` fills omitted fields from `Template::BLANK`. It creates data for your own code. Version 0.1.1 requires a built-in `Provider` for loading and rendering. Adding a new provider to that enum requires a source change.

### Access the underlying agent

```rust
use verbaflow::{Engine, Provider};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let engine = Engine::new("./models", Provider::Lfm25350m).await?;
    println!("Loaded {}", engine.provider.name());
    let _agent = &engine.agent;
    Ok(())
}
```

Use `Engine` when integrating with Rig directly. Its zero-argument `translate()` is a placeholder that returns an empty string in 0.1.1. Use `VerbaFlow::translate` for translation.

## Downloads and logging

The cache path is `<base directory>/<32 hexadecimal characters>.gguf`. The filename depends on the provider ID, download URL and source URL. Changing any of them selects a different cache entry.

To inspect the expected path without downloading, add `blake3 = "1"` to your dependencies. The exported `format_hash!` macro resolves this crate in the calling project.

```rust
use verbaflow::{format_hash, Provider};

fn main() {
    let t = Provider::Lfm25350m.template();
    if let Some(url) = t.download {
        let key = format_hash!("{}-{}-{}", t.provider, url, t.source);
        println!("./models/{key}.gguf");
    }
}
```

The downloader checks whether the path exists. If a partial file prevents loading, remove that file and initialize the translator again.

For download progress, add these dependencies to your application.

```toml
tracing = "0.1"
tracing-subscriber = "0.3"
```

Initialize logging once before the first call to `VerbaFlow::new`.

```rust
fn init_logging() {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_max_level(tracing::Level::INFO)
        .init();
}
```

## Error handling

Empty or whitespace-only text, source and target values produce `Error::TranslateError`. Reserved model tokens can produce `Error::RenderError`. Handle initialization errors separately from request errors.

```rust
use verbaflow::{Error, Provider, RenderError, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let translator = VerbaFlow::new("./models", Provider::Lfm25350m).await?;
    match translator.translate("Hello!", "English", "German").await {
        Ok(text) => println!("{text}"),
        Err(Error::TranslateError(reason)) => eprintln!("{reason}"),
        Err(Error::RenderError(RenderError::ControlMarker(token))) => {
            eprintln!("Reserved token in input: {token}");
        }
        Err(other) => return Err(other),
    }
    Ok(())
}
```

For example, `translator.translate("   ", "English", "German").await` fails before inference. Requesting an unavailable prompt, such as `Variant::Baseline` on `Provider::Lfm25350m`, yields `RenderError::MissingVariant` from `render`.

## Hardware options

The default feature set is empty. Choose the backend that matches your hardware and install its [native build prerequisites](https://github.com/ggml-org/llama.cpp/blob/master/docs/build.md).

| Feature | Use | Example in an application with VerbaFlow as a dependency |
| --- | --- | --- |
| Default | CPU | `cargo build --release` |
| `openmp` | OpenMP CPU parallelism | `cargo build --release --features verbaflow/openmp` |
| `gpu-cuda` | NVIDIA CUDA | `cargo build --release --features verbaflow/gpu-cuda` |
| `gpu-metal` | Apple Metal | `cargo build --release --features verbaflow/gpu-metal` |
| `gpu-vulkan` | Vulkan | `cargo build --release --features verbaflow/gpu-vulkan` |
| `gpu-rocm` | AMD ROCm | `cargo build --release --features verbaflow/gpu-rocm` |
| `cli` | Bundled demonstration binary | `cargo install verbaflow --version '=0.1.1' --features cli --locked` |

For persistent CUDA support, replace the VerbaFlow dependency line in `Cargo.toml` with this entry.

```toml
verbaflow = { version = "=0.1.1", features = ["gpu-cuda"] }
```

## Run the demo

Install the published binary and run it from a writable directory.

```bash
cargo install verbaflow --version '=0.1.1' --features cli --locked
verbaflow
```

From a checkout of the 0.1.1 source, you can run the same demo directly.

```bash
cargo run --release --features cli --bin verbaflow
```

The demo loads `Provider::Gemma31bIt` under `./temp/models`, prints its configured languages and translates a fixed English greeting into German, Arabic, Spanish, Hindi, Polish, Russian and Turkish. It takes no translation arguments.

## License

VerbaFlow is available under MIT OR Apache-2.0. Model weights have separate licenses. Review the linked model cards before deploying or redistributing weights.

---

<div align="center">

Made for multilingual applications with Rust.

</div>
