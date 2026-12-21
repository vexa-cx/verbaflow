
#[derive(Default)]
pub struct SmolLM2;
impl super::Models for SmolLM2 {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "SmolLM2-360M-Instruct"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/bartowski/SmolLM2-360M-Instruct-GGUF/resolve/main/SmolLM2-360M-Instruct-Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct Qwen3_06b;
impl super::Models for Qwen3_06b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str {
        "Qwen_Qwen3-0.6B-GGUF"
    }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/bartowski/Qwen_Qwen3-0.6B-GGUF/resolve/main/Qwen_Qwen3-0.6B-Q4_K_M.gguf"
    }
}
