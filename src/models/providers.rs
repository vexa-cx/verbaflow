#[derive(Default)]
pub struct Plamo308b;
impl super::Models for Plamo308b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "plamo-3-translate-0.8b-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/pfnet/plamo-3-translate-0.8b-GGUF/resolve/main/plamo-3-translate-0.8b-Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct HyMT318B;
impl super::Models for HyMT318B {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "Hy-MT3-1.8B-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/resolve/main/Hy-MT3-1.8B-Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct Plamo32b;
impl super::Models for Plamo32b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "plamo-3-translate-2b-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/pfnet/plamo-3-translate-2b-GGUF/resolve/main/plamo-3-translate-2b-Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct MiniTranslator2b;
impl super::Models for MiniTranslator2b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "MiniTranslator-2B-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/Caldalis/MiniTranslator-2B-GGUF/resolve/main/MiniTranslator-2B-Q4_K_M.gguf"
    }
}
#[derive(Default)]
pub struct EuroLlm17b;
impl super::Models for EuroLlm17b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "EuroLLM-1.7B-Instruct-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/mradermacher/EuroLLM-1.7B-Instruct-GGUF/resolve/main/EuroLLM-1.7B-Instruct.Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct Milmmt461b;
impl super::Models for Milmmt461b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "MiLMMT-46-1B-v1.0-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/mradermacher/MiLMMT-46-1B-v1.0-GGUF/resolve/main/MiLMMT-46-1B-v1.0.Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct TowerPlus2b;
impl super::Models for TowerPlus2b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "Tower-Plus-2B-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/DZgas/Tower-Plus-2B-GGUF/resolve/main/Tower-Plus-2B.Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct Nllb600m;
impl super::Models for Nllb600m {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "nllb-200-distilled-600M-gguf-q4_k_m" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/keisuke-miyako/nllb-200-distilled-600M-gguf-q4_k_m/resolve/main/nllb-200-distilled-600M-q4_k_m.gguf"
    }
}

#[derive(Default)]
pub struct LlaMaestra1b;
impl super::Models for LlaMaestra1b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "LlaMaestra-3.2-1B-Translation-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/mradermacher/LlaMaestra-3.2-1B-Translation-GGUF/resolve/main/LlaMaestra-3.2-1B-Translation.Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct CatTranslate14b;
impl super::Models for CatTranslate14b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "CAT-Translate-1.4b-gguf" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/mmnga-o/CAT-Translate-1.4b-gguf/resolve/main/CAT-Translate-1.4b-Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct SmolMaestra17b;
impl super::Models for SmolMaestra17b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "SmolMaestra-1.7b-Translation-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/mradermacher/SmolMaestra-1.7b-Translation-GGUF/resolve/main/SmolMaestra-1.7b-Translation.Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct HyMT218B;
impl super::Models for HyMT218B {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "Hy-MT2-1.8B-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/tencent/Hy-MT2-1.8B-GGUF/resolve/main/Hy-MT2-1.8B-Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct HyMT1518B;
impl super::Models for HyMT1518B {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "HY-MT1.5-1.8B-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/tencent/HY-MT1.5-1.8B-GGUF/resolve/main/HY-MT1.5-1.8B-Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct IndexTranslate2b;
impl super::Models for IndexTranslate2b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "Index-Translate-2B-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/IndexTeam/Index-Translate-2B-GGUF/resolve/main/Index-Translate-2B.Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct Madlad4003b;
impl super::Models for Madlad4003b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "madlad400-3b-mt-Q4_K_M-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/MisterAI/madlad400-3b-mt-Q4_K_M-GGUF/resolve/main/madlad400-3b-mt-q4_k_m.gguf"
    }
}

#[derive(Default)]
pub struct TranslateGemma4B;
impl super::Models for TranslateGemma4B {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "TranslateGemma-4B-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/42ailab/TranslateGemma-4B-GGUF/resolve/main/translategemma-4b-it-Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct Murasaki4b;
impl super::Models for Murasaki4b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "Murasaki-4B-v0.3-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/mradermacher/Murasaki-4B-v0.3-GGUF/resolve/main/Murasaki-4B-v0.3.Q4_K_M.gguf"
    }
}

#[derive(Default)]
pub struct RivaTranslate4b;
impl super::Models for RivaTranslate4b {
    fn name(&self) -> &'static str { "model.gguf" }
    fn model_path(&self) -> &'static str { "Riva-Translate-4B-Instruct-v1.1-GGUF" }
    fn weights_url(&self) -> &'static str {
        "https://huggingface.co/mradermacher/Riva-Translate-4B-Instruct-v1.1-GGUF/resolve/main/Riva-Translate-4B-Instruct-v1.1.Q4_K_M.gguf"
    }
}