//! The template types. Everything is `'static`, so templates are compile-time constants.

/// Everything known about one model's prompt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Template {
    /// Provider name, equal to the enum variant.
    pub provider: &'static str,
    /// Human readable model name.
    pub model: &'static str,
    /// Where the template comes from.
    pub source: &'static str,
    /// Direct link to one GGUF file (a quantized copy, not always by the model author).
    pub download: Option<&'static str>,
    /// How far the template was checked.
    pub verified: &'static str,
    /// Prompt format notes.
    pub format: &'static str,
    /// What to put into the language placeholders.
    pub placeholders: Option<&'static str>,
    /// Default chat messages; empty if the model has none.
    pub messages: &'static [Message],
    /// Chat messages for pairs that involve Chinese.
    pub messages_for_chinese_pairs: &'static [Message],
    /// Chat messages without the added system prompt.
    pub messages_baseline: &'static [Message],
    /// Full prompt string for a completions endpoint.
    pub raw_prompt: Option<&'static str>,
    /// Encoder input for sequence-to-sequence models.
    pub input: Option<&'static str>,
    /// Stop strings.
    pub stop: &'static [&'static str],
    /// Sampling parameters.
    pub params: Option<Params>,
    /// Chat template argument `enable_thinking`.
    pub enable_thinking: Option<bool>,
    /// Supported languages; empty when the list is not included.
    pub languages: &'static [&'static str],
    /// Limits of the language list.
    pub languages_note: Option<&'static str>,
    /// License warning.
    pub license_note: Option<&'static str>,
    /// Language detection settings.
    pub detect: Detect,
}

impl Template {
    /// The empty template that [`template!`](crate::template) starts from.
    pub const BLANK: Self = Self {
        provider: "",
        model: "",
        source: "",
        download: None,
        verified: "",
        format: "",
        placeholders: None,
        messages: &[],
        messages_for_chinese_pairs: &[],
        messages_baseline: &[],
        raw_prompt: None,
        input: None,
        stop: &[],
        params: None,
        enable_thinking: None,
        languages: &[],
        languages_note: None,
        license_note: None,
        detect: Detect {
            messages: &[],
            status: "",
            max_new_tokens: None,
            temperature: None,
        },
    };
}

/// One chat message of a template.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Message {
    /// Who speaks.
    pub role: Role,
    /// Text or parts.
    pub content: Content,
}

/// A system message.
pub const fn system(text: &'static str) -> Message {
    Message {
        role: Role::System,
        content: Content::Text(text),
    }
}

/// A user message.
pub const fn user(text: &'static str) -> Message {
    Message {
        role: Role::User,
        content: Content::Text(text),
    }
}

/// Chat role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// System prompt.
    System,
    /// User turn.
    User,
}

/// Message content.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Content {
    /// Plain string.
    Text(&'static str),
    /// Structured parts (TranslateGemma).
    Parts(&'static [Part]),
}

/// TranslateGemma content part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    /// Part type, `text`.
    pub kind: &'static str,
    /// Source language code.
    pub source_lang_code: &'static str,
    /// Target language code.
    pub target_lang_code: &'static str,
    /// Text to translate.
    pub text: &'static str,
}

/// Sampling parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    /// Temperature.
    pub temperature: f32,
    /// Nucleus sampling.
    pub top_p: Option<f32>,
    /// Top-k sampling.
    pub top_k: Option<u32>,
    /// Repetition penalty.
    pub repetition_penalty: Option<f32>,
    /// Context window in tokens; 0 means unknown. Set on the server, not per request.
    pub context_size: u32,
    /// Generation limit in tokens; 0 means unknown, so leave it out of the request.
    pub max_output_tokens: u64,
}

impl Params {
    /// Greedy decoding, both limits unknown.
    pub const DEFAULT: Self = Self {
        temperature: 0.0,
        top_p: None,
        top_k: None,
        repetition_penalty: None,
        context_size: 0,
        max_output_tokens: 0,
    };

    /// Returns a copy with this temperature.
    pub const fn with_temperature(mut self, value: f32) -> Self {
        self.temperature = value;
        self
    }

    /// Returns a copy with this top-p; `None` leaves it to the server.
    pub const fn with_top_p(mut self, value: Option<f32>) -> Self {
        self.top_p = value;
        self
    }

    /// Returns a copy with this top-k; `None` leaves it to the server.
    pub const fn with_top_k(mut self, value: Option<u32>) -> Self {
        self.top_k = value;
        self
    }

    /// Returns a copy with this repetition penalty; `None` leaves it to the server.
    pub const fn with_repetition_penalty(mut self, value: Option<f32>) -> Self {
        self.repetition_penalty = value;
        self
    }

    /// Returns a copy with this context window.
    pub const fn with_context_size(mut self, value: u32) -> Self {
        self.context_size = value;
        self
    }

    /// Returns a copy with this generation limit.
    pub const fn with_max_output_tokens(mut self, value: u64) -> Self {
        self.max_output_tokens = value;
        self
    }
}

/// Language detection settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Detect {
    /// Empty when the model cannot be used for detection.
    pub messages: &'static [Message],
    /// Test status, or why detection is unavailable.
    pub status: &'static str,
    /// Generation limit.
    pub max_new_tokens: Option<u32>,
    /// Temperature.
    pub temperature: Option<f32>,
}