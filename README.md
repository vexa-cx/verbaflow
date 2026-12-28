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
- 📦 Automatic model downloads
- ⚡ Asynchronous translation with streaming output
- 🔎 Local source language detection
- 💾 Compressed translation cache with optional file persistence and expiration
- 🚀 CUDA, Vulkan, Metal and ROCm support
- 🧩 Custom GGUF model support

## Quick start

Translate text locally using this checkout. This example downloads the [LFM2.5 350M GGUF](https://huggingface.co/LiquidAI/LFM2.5-350M-GGUF) on first use (about 229 MB), then reuses the loaded model for two translations.

### 1. Create a project

```bash
cargo new local-translator
cd local-translator
```

Add these entries under the existing `[dependencies]` heading in `Cargo.toml`. This example assumes the extracted `verbaflow-dev` directory is next to `local-translator`. Adjust the path if needed.

```toml
verbaflow = { path = "../verbaflow-dev" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The default build uses local CPU inference. Have a C/C++ toolchain, libclang and CMake available for the native llama.cpp build. See [hardware options](#hardware-options) for GPU builds.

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

## Detect a language and stream a translation

To identify text without loading a model, use `Language::detect`. Empty or inconclusive input returns `None`.

```rust
use verbaflow::Language;

assert_eq!(Language::detect("Bonjour tout le monde !"), Some(Language::French));
```

With a loaded translator, `detect_language` returns `Result<Option<Language>, Error>`. Use it to display the detected language or reuse the result. To translate directly, pass `"auto"` as the source to either `translate` or `translate_stream`.

```rust
use std::io::{self, Write};
use verbaflow::{Provider, StreamExt, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let translator = VerbaFlow::new("./models", Provider::Lfm25350m).await?;
    let text = "The library opens at nine every morning and closes at six in the evening.";
    let mut stream = translator.translate_stream(text, "auto", "German").await?;
    while let Some(fragment) = stream.next().await {
        print!("{}", fragment?);
        io::stdout().flush()?;
    }
    println!();

    if let Some(language) = translator.detect_language(text).await? {
        println!("Detected {language} ({})", language.code());
        let french = translator.translate(text, language.name(), "French").await?;
        println!("{french}");
    }
    Ok(())
}
```

- Import `verbaflow::StreamExt` for `.next()`. Each item carries a new text fragment or a generation error. Append fragments in order, preserving spaces and line breaks. Both methods trim outer whitespace and omit reasoning blocks, even when a `<think>` tag spans multiple fragments. A stream excludes the repeated final response.
- Detection runs locally. VerbaFlow accepts a reliable [Whatlang](https://crates.io/crates/whatlang) result or a lower-confidence result confirmed by [Whichlang](https://crates.io/crates/whichlang). Otherwise, if the provider defines a detection prompt, VerbaFlow uses its temperature and token limit for a separate request. Model errors are propagated.
- A model reply of `und`, nonlinguistic input or inconclusive detection gives `Ok(None)`. Automatic translation then returns `Error::UndeterminedLanguage`. Short or mixed-language text can be ambiguous. Supply an explicit source in that case. Empty input and reserved control markers produce errors.
- Detection does not verify translation support. With `"auto"`, VerbaFlow chooses a source name or a provider code. If a code requires a specific script or locale, supply it explicitly. Use the provider's expected target format as usual.

## Translation cache

`VerbaFlow::new` creates an in-memory cache. Both `translate` and `translate_stream` look up the same entry for a provider, input text, resolved source label and target label. For example, on `Lfm25350m`, an automatic detection of English shares a result with an explicit `"English"` request. An explicit `"en"` is a different prompt and gets its own entry.

- A cached stream returns the entire saved translation in one fragment. Fresh streams deliver incremental text. Read through the end of the stream to commit the completed, trimmed translation. Failed, interrupted and dropped streams do not save partial output.
- The cache uses raw bytes, FSST or Zstandard, depending on payload size and compression savings. The default cache lasts for the lifetime of the translator. Use `cache_mut()` to set a time limit for new entries or opt into storage across restarts. Only one cache can open a given file at a time.
- The file contains translation results in readable or compressed form. Treat it as sensitive data. It is separate from the model weights.

```rust
use std::time::Duration;
use verbaflow::{Provider, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let mut translator = VerbaFlow::new("./models", Provider::Lfm25350m).await?;
    translator.cache_mut().set_persistent("./translations.db")?;
    translator.cache_mut().set_ttl(Some(Duration::from_secs(3600)));

    let text = translator.translate("Bonjour tout le monde !", "auto", "English").await?;
    println!("{text}");
    println!("{} cached translations", translator.cache().stats().entries);
    translator.cache().sync()?;
    Ok(())
}
```

## Choose a model

[Browse the model directory](SUPPORTED_MODELS.md) for download sizes, language coverage, memory estimates and CPU samples. The [registry](src/providers.rs) contains 73 templates. A template can describe a model even when the high-level translator cannot run it.

| Task | Provider | Source and target arguments |
| --- | --- | --- |
| Small multilingual CPU model | `Provider::Lfm25350m` | `"English"`, `"German"` |
| Multilingual instruction model | `Provider::Gemma31bIt` | `"English"`, `"Spanish"` |
| English ↔ Japanese | `Provider::Lfm2350mEnJpMt` | `"Japanese"`, `"English"` |
| Japanese → Chinese only | `Provider::Murasaki4b` | `"Japanese"`, `"Chinese"` |
| PLaMo raw prompt | `Provider::Plamo308b` | `"ja"`, `"en"` |

### Inspect providers before downloading

Provider names ignore ASCII case and surrounding whitespace. Both `Provider::from_str("EuroLlm9b")` and `"eurollm9b".parse::<Provider>()` return `Ok(Provider::EuroLlm9b)`. Unknown names return `ParseProviderError`.

This standalone program prints the download URL and lists configured languages without loading model files.

```rust
use std::str::FromStr;
use verbaflow::{Language, Provider};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let requested = std::env::args().nth(1).unwrap_or_else(|| "Lfm25350m".into());
    let provider = Provider::from_str(&requested)?;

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

Run it with `cargo run --release -- eurollm9b`. To print every ID, use `for p in Provider::ALL { println!("{}", p.name()); }` inside `main`.

**Before loading a model**, check its prompt type as well as its download URL.

| Provider or prompt | Behavior in this checkout |
| --- | --- |
| Plain-text chat or raw prompt | `translate` and `translate_stream` send the default prompt to the local agent. The backend must support the model architecture. |
| TranslateGemma | Rendering produces structured chat parts. Use a compatible external backend. The high-level translator rejects these parts. |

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

The list can be partial or empty. Two listed languages do not guarantee both directions. The engine inserts explicit language strings as supplied. The source value `"auto"` requests detection. Check `provider.template().placeholders` before choosing names, codes or localized labels.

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

Runtime conversion caches each distinct static list for the process lifetime. The runtime macro and `from_codes` skip unknown entries. `translator.list_raw()` preserves the original provider spellings. Prefer `try_from_codes` for fallible lookup or `parse_from` for individual user inputs. The constant form requires one valid language per entry.

## Render prompts without inference

`Provider::render` builds a prompt without loading weights. Use it to inspect a template, choose an alternate variant or forward a request to another backend.

### Chat and raw text

```rust
use verbaflow::{ChatContent, Prompt, Provider, RenderError, Request, Variant};

fn main() -> Result<(), RenderError> {
    for (provider, source, target) in [
        (Provider::Lfm25350m, "English", "German"),
        (Provider::Plamo308b, "en", "de"),
        (Provider::TranslateGemma4B, "en", "de"),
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
        }
    }
    Ok(())
}
```

The default renderer prefers chat messages, then raw text.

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

The builder methods return a modified copy. Neither constructor accepts parameter overrides. The engine uses the provider's context size, output limit, temperature and top-p. Missing or zero limits default to 4,096 context tokens and 1,024 output tokens. The engine does not forward top-k or repetition penalty in this release.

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

`template!` fills omitted fields from `Template::BLANK`. It creates data for your own code. VerbaFlow requires a built-in `Provider` for loading and rendering. Adding a new provider to that enum requires a source change.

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

Use `Engine` when integrating with Rig directly. Its zero-argument `translate()` is a placeholder that returns an empty string. Use `VerbaFlow::translate` for translation.

## Downloads and logging

The model cache path is `<base directory>/<32 hexadecimal characters>.gguf`. The filename depends on the provider ID, download URL and source URL. Changing any of them selects a different cache entry.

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

## CLI releases

Download an archive from [GitHub Releases](https://github.com/vexa-cx/verbaflow/releases) and check it against `SHA256SUMS`. Extract it and run `./verbaflow --models` or `.\verbaflow.exe --models` on Windows. Model weights are separate and download on first use.

| Platform | x86_64 | ARM64 |
| --- | --- | --- |
| Linux (Ubuntu 24.04 build) | CPU, OpenMP, Vulkan, CUDA, ROCm | CPU, OpenMP, Vulkan, CUDA (SBSA) |
| Windows (MSVC) | CPU, OpenMP, Vulkan, CUDA | CPU, OpenMP |
| macOS | CPU, OpenMP, Metal | CPU, OpenMP, Metal |

Choose CPU if unsure. Windows builds may require the Microsoft Visual C++ Redistributable. OpenMP uses libgomp on Linux, the MSVC runtime on Windows and Homebrew libomp on macOS. Vulkan needs a compatible driver and loader. Metal requires a Metal-capable Mac. CUDA needs an NVIDIA driver compatible with CUDA 12.8 and, on Windows, CUDA 12.8 runtime and cuBLAS DLLs on PATH. The Linux ARM64 CUDA build targets SBSA servers. ROCm needs matching AMD hardware, ROCm 7.1.1 and the HIP, hipBLAS and rocBLAS libraries on the loader path.

### Publishing a release

Commit the workflow and Cargo.lock before pushing a new tag. Every new tag triggers 21 native build jobs, which can consume substantial Actions minutes. Protect release tags and restrict creation to trusted maintainers. The publish job uses the built-in GitHub token. It requires CPU archives for Linux x86_64, Windows x86_64 and macOS ARM64. Other failed builds appear in the release notes. The workflow leaves existing releases untouched. Hosted jobs check CLI startup for CPU, OpenMP and Metal. Test GPU inference separately on matching hardware.

## Hardware options

The CLI is enabled by default. Library users can set `default-features = false` to skip CLI dependencies. Choose the backend that matches your hardware and install its [native build prerequisites](https://github.com/ggml-org/llama.cpp/blob/master/docs/build.md).

| Feature | Use | Example in an application with VerbaFlow as a dependency |
| --- | --- | --- |
| Default | CPU | `cargo build --release` |
| `openmp` | OpenMP CPU parallelism | `cargo build --release --features verbaflow/openmp` |
| `gpu-cuda` | NVIDIA CUDA | `cargo build --release --features verbaflow/gpu-cuda` |
| `gpu-metal` | Apple Metal | `cargo build --release --features verbaflow/gpu-metal` |
| `gpu-vulkan` | Vulkan | `cargo build --release --features verbaflow/gpu-vulkan` |
| `gpu-rocm` | AMD ROCm | `cargo build --release --features verbaflow/gpu-rocm` |
| `cli` | CLI (enabled by default) | `cargo install --path .` |

For persistent CUDA support, replace the VerbaFlow dependency line in `Cargo.toml` with this entry.

```toml
verbaflow = { path = "../verbaflow-dev", features = ["gpu-cuda"] }
```

## Run the CLI

Install from the project directory with `cargo install --path .`. For example, run `verbaflow --models` after installation.

Use `--supported-models` (alias `--models`) to list every registered provider ID and model name without downloading weights. Each row starts with the ID accepted by `Provider::from_str`. Models that need an external backend for structured input are marked in the list.

Use `--list` to print the configured language codes and names without downloading weights. Use `--detect` for model-free language identification. It prints a language code or `und` if detection is inconclusive. The translation commands stream output. Add `--cache` to reuse completed results between runs, or `--from` to supply a known source language.

```bash
cargo run --release -- --supported-models
cargo run --release -- --list
cargo run --release -- --detect "Bonjour tout le monde !"
cargo run --release -- --to German --cache translations.db "Bonjour tout le monde !"
cargo run --release -- --from English --to French "Good morning!"
```

The CLI uses `Provider::Qwen3508b` with weights in `./temp/models`. With no arguments, it translates the demo greeting into the first configured target (Standard Arabic). Only translated text goes to stdout during translation. Agent tracing is off by default. Use `RUST_LOG=info verbaflow --to French "Good morning!"` to enable diagnostics on stderr or `RUST_LOG=off` to override a global log setting. Native llama.cpp logs are controlled separately by `RIG_LLAMA_CPP_LOGS` and are off by default. Errors still appear on stderr.

## Tests

`cargo test` runs the offline tests and builds the demo. To run the optional model test, use the following command. It downloads LFM2.5 350M on first use and compares streamed text with a separate complete translation and verifies that both APIs reuse cached results. Set `VERBAFLOW_MODEL_DIR` to reuse a cache outside `temp/models`.

```bash
cargo test --test local_model -- --ignored --nocapture
```

## License

VerbaFlow is available under MIT OR Apache-2.0. Model weights have separate licenses. Review the linked model cards before deploying or redistributing weights.

---

<div align="center">

Made for multilingual applications with Rust.

</div>
