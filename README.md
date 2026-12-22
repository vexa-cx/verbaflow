<div align="center">

# VerbaFlow

**Local AI translation, directly from Rust.**

A lightweight Rust library for translating text with local GGUF language models —
with automatic model downloads, an async API, and optional GPU acceleration.

[![Rust](https://img.shields.io/badge/Rust-2021-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![GitHub stars](https://img.shields.io/github/stars/vexa-cx/verbaflow?style=for-the-badge&logo=github)](https://github.com/vexa-cx/verbaflow/stargazers)
[![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue?style=for-the-badge)](https://github.com/vexa-cx/verbaflow)
[![Built with llama.cpp](https://img.shields.io/badge/inference-llama.cpp-8A2BE2?style=for-the-badge)](https://github.com/ggml-org/llama.cpp)

[![Crates.io](https://img.shields.io/crates/v/verbaflow?style=for-the-badge)](https://crates.io/crates/verbaflow)
[![Documentation](https://img.shields.io/docsrs/verbaflow?style=for-the-badge)](https://docs.rs/verbaflow)
[![Deps.rs Repository Dependencies](https://img.shields.io/deps-rs/repo/github/vexa-cx/verbaflow?style=for-the-badge)](https://deps.rs/crate/verbaflow/latest)

</div>

---

## Overview

`verbaflow` brings local, model-powered translation to Rust applications. It loads a GGUF language model through `rig-llama-cpp`, builds a translation agent with `rig`, and exposes a small asynchronous API for translating text and querying the selected model's language capabilities.

Model weights are downloaded automatically on first use and stored in a directory you choose. Once the model is available locally, translation runs through the local inference engine instead of a hosted translation API.

## Features

- **Local inference** — run translations with GGUF models through llama.cpp.
- **Simple async API** — load a model once, then translate as often as needed.
- **Automatic model setup** — download missing model weights and reuse them on later runs.
- **Built-in model providers** — choose from a collection of translation-focused models.
- **Language discovery** — ask the selected model which languages it can understand.
- **Translation-focused prompts** — preserve meaning, tone, names, formatting, URLs, code, and other structured content while returning only the translation.
- **Hardware options** — build with optional Vulkan, CUDA, Metal, ROCm, or OpenMP support.
- **Custom providers** — implement the `Models` trait to load a different compatible GGUF model.

> Language coverage and translation quality depend on the model you select. `list_all()` is model-generated guidance, not a verified compatibility database.

## Installation

Add `verbaflow` from GitHub to your `Cargo.toml`:

```toml
[dependencies]
verbaflow = { git = "https://github.com/vexa-cx/verbaflow" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The repository currently declares version `0.1.0` in `Cargo.toml`. The Git dependency keeps the example tied directly to this repository.

## Quick start

The following example uses the built-in `Murasaki4b` provider. On the first run, VerbaFlow downloads the model into the `models` directory. Later runs reuse the downloaded file.

```rust
use verbaflow::{Murasaki4b, VerbaFlow};

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    // The model is downloaded automatically if it is not already present.
    let translator = VerbaFlow::new("./models", &Murasaki4b::default()).await?;

    let translated = translator
        .translate("Hello, my friend!", "English", "German")
        .await?;

    println!("{translated}");

    Ok(())
}
```

The model is stored below the directory passed to `VerbaFlow::new`, using the provider's configured model directory and filename. For `Murasaki4b`, the resulting layout is:

```text
models/
└── Murasaki-4B-v0.3-GGUF/
    └── model.gguf
```

The model file can be large. Make sure the machine has enough disk space and an internet connection for the initial download.

## API

### Create a translator

```rust
let translator = VerbaFlow::new("./models", &Murasaki4b::default()).await?;
```

`VerbaFlow::new` takes:

| Argument | Description |
| --- | --- |
| `path` | Base directory used to store downloaded model files. |
| `models` | A provider implementing the `Models` trait. |

The current implementation uses a 4,096-token context and a maximum output length of 1,024 tokens.

### Translate text

```rust
let result = translator
    .translate("Good morning!", "English", "German")
    .await?;

println!("{result}");
```

`translate` accepts the input text, source language, and target language. It returns the generated translation as a `String`. Empty text or empty language names are rejected with a `TranslateError`.

### List supported languages

```rust
let languages: Vec<String> = translator.list_all().await?;
println!("{languages:#?}");
```

For the model's raw response:

```rust
let languages = translator.list_all_as_string().await?;
println!("{languages}");
```

These methods prompt the loaded model to report the languages it understands. Their result can vary by model and should be treated as an estimate rather than a fixed, independently validated list.

## Built-in model providers

VerbaFlow includes providers for the following GGUF model variants. Each provider supplies the model filename, local directory name, and download URL.

| Provider | Model family |
| --- | --- |
| `Plamo308b` | PLaMo-3-Translate 0.8B |
| `HyMT318B` | HY-MT3 1.8B |
| `Plamo32b` | PLaMo-3-Translate 2B |
| `MiniTranslator2b` | MiniTranslator 2B |
| `EuroLlm17b` | EuroLLM 1.7B |
| `Milmmt461b` | MiLMMT-46 1B |
| `TowerPlus2b` | Tower-Plus 2B |
| `Nllb600m` | NLLB-200 distilled 600M |
| `LlaMaestra1b` | LlaMaestra 1B |
| `CatTranslate14b` | CAT-Translate 1.4B |
| `SmolMaestra17b` | SmolMaestra 1.7B |
| `HyMT218B` | HY-MT2 1.8B |
| `HyMT1518B` | HY-MT1.5 1.8B |
| `IndexTranslate2b` | Index-Translate 2B |
| `Madlad4003b` | MADLAD-400 3B |
| `TranslateGemma4B` | TranslateGemma 4B |
| `Murasaki4b` | Murasaki 4B v0.3 |
| `RivaTranslate4b` | Riva-Translate 4B Instruct v1.1 |

Use a provider by passing its default value to `VerbaFlow::new`:

```rust
use verbaflow::{HyMT318B, VerbaFlow};

let translator = VerbaFlow::new("./models", &HyMT318B::default()).await?;
```

Model sizes, language coverage, quality, memory requirements, and licenses differ. Check the original model card and license before choosing a model for your application or redistributing it.

## Bring your own model

You can add a provider by implementing the public `Models` trait. The model must be compatible with the llama.cpp GGUF loader used by `rig-llama-cpp`.

```rust
use verbaflow::{Models, VerbaFlow};

#[derive(Default)]
struct MyTranslationModel;

impl Models for MyTranslationModel {
    fn name(&self) -> &'static str {
        "model.gguf"
    }

    fn model_path(&self) -> &'static str {
        "my-translation-model"
    }

    fn weights_url(&self) -> &'static str {
        "https://example.com/path/to/model.gguf"
    }
}

#[tokio::main]
async fn main() -> Result<(), verbaflow::Error> {
    let translator = VerbaFlow::new("./models", &MyTranslationModel).await?;

    let result = translator
        .translate("Hello!", "English", "German")
        .await?;

    println!("{result}");
    Ok(())
}
```

The provider's `model_path()` is appended to the base directory, `name()` is used as the model filename, and `weights_url()` is used when the file is missing.

## Feature flags

The default feature set is empty. Optional features configure the underlying llama.cpp build or enable the demonstration binary.

| Feature | Description |
| --- | --- |
| `cli` | Enables the `verbaflow` binary and its `anyhow`, `clap`, and `tracing-subscriber` dependencies. |
| `gpu-vulkan` | Enables Vulkan support in `rig-llama-cpp`. |
| `gpu-cuda` | Enables CUDA support in `rig-llama-cpp`. |
| `gpu-metal` | Enables Metal support in `rig-llama-cpp`. |
| `gpu-rocm` | Enables ROCm support in `rig-llama-cpp`. |
| `openmp` | Enables OpenMP support in `rig-llama-cpp`. |

Enable a backend when building your application:

```toml
[dependencies]
verbaflow = {
    git = "https://github.com/vexa-cx/verbaflow",
    features = ["gpu-cuda"],
}
```

Choose the backend supported by your target machine and follow the llama.cpp build requirements for that backend. GPU features also require the corresponding native toolchain and compatible runtime hardware.

## Demo binary

The repository includes a small example binary. Run it with the `cli` feature:

```bash
cargo run --features cli --bin verbaflow
```

The current binary is a demonstration runner: it loads `Murasaki4b`, prints the model's reported language list, and demonstrates English translations into German, Arabic, and Spanish. It stores the model under `./temp/models` relative to the working directory.

## Logging and downloads

When a model file is missing, VerbaFlow downloads it using [`resumo`](https://github.com/p1mo/resumo) with tracing-based progress reporting. Configure a tracing subscriber in your application to see those events:

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt"] }
```

```rust
tracing_subscriber::fmt()
    .with_target(false)
    .with_level(true)
    .with_max_level(tracing::Level::INFO)
    .init();
```

The model is not downloaded again while the expected model file remains in its configured location.

## Runtime notes

- The first initialization may take a while because it downloads the model and initializes the local inference engine.
- Subsequent initializations reuse the local weights, but model loading still requires memory and startup time.
- Translation performance depends heavily on model size, quantization, CPU/GPU, and available memory.
- The current public translation method returns a completed `String`; it does not expose token-by-token streaming.
- Model weights are provided by their respective upstream authors. Their licenses and usage terms are separate from VerbaFlow's crate license.

## License

VerbaFlow declares `MIT OR Apache-2.0` in its package metadata. Model weights are distributed under their own upstream licenses; check those terms separately before use or redistribution.

---

<div align="center">

Made for multilingual applications with Rust.

</div>
