
#[derive(Default)]
pub struct SmolLM2;
impl super::Models for SmolLM2 {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "SmolLM2-360M-Instruct-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/bartowski/SmolLM2-360M-Instruct-GGUF/resolve/main/SmolLM2-360M-Instruct-Q4_K_M.gguf"
    }
}



#[derive(Default)]
pub struct Qwen306b;
impl super::Models for Qwen306b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "Qwen_Qwen3-0.6B-Q4_K_M-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/bartowski/Qwen_Qwen3-0.6B-GGUF/resolve/main/Qwen_Qwen3-0.6B-Q4_K_M.gguf"
    }
}



#[derive(Default)]
pub struct Qwen317b;
impl super::Models for Qwen317b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "Qwen3-1.7B-Q3_K_M-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/tensorblock/Qwen_Qwen3-1.7B-GGUF/resolve/main/Qwen3-1.7B-Q3_K_M.gguf"
    }
}



#[derive(Default)]
pub struct MiniTranslator2b;
impl super::Models for MiniTranslator2b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "MiniTranslator-2B-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/Caldalis/MiniTranslator-2B-GGUF/resolve/main/MiniTranslator-2B-Q4_K_M.gguf"
    }
}



#[derive(Default)]
pub struct Plamo308b;
impl super::Models for Plamo308b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "plamo-3-translate-0.8b-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/pfnet/plamo-3-translate-0.8b-GGUF/resolve/main/plamo-3-translate-0.8b-Q4_K_M.gguf"
    }
}



#[derive(Default)]
pub struct Plamo32b;
impl super::Models for Plamo32b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "plamo-3-translate-2b-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/pfnet/plamo-3-translate-2b-GGUF/resolve/main/plamo-3-translate-2b-Q4_K_M.gguf"
    }
}



#[derive(Default)]
pub struct TranslateGemma4B;
impl super::Models for TranslateGemma4B {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "TranslateGemma-4B-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/42ailab/TranslateGemma-4B-GGUF/resolve/main/translategemma-4b-it-Q4_K_M.gguf"
    }
}



#[derive(Default)]
pub struct HyMT318B;
impl super::Models for HyMT318B {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "Hy-MT3-1.8B-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/resolve/main/Hy-MT3-1.8B-Q4_K_M.gguf"
    }
}




#[derive(Default)]
pub struct Llama321b;
impl super::Models for Llama321b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "Llama-3.2-1B-Instruct-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/unsloth/Llama-3.2-1B-Instruct-GGUF/resolve/main/Llama-3.2-1B-Instruct-Q3_K_S.gguf"
    }
}





#[derive(Default)]
pub struct Gemma31b;
impl super::Models for Gemma31b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "gemma-3-1b-it-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/unsloth/gemma-3-1b-it-GGUF/resolve/main/gemma-3-1b-it-Q4_K_M.gguf"
    }
}
