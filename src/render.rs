//! Placeholder substitution.

use crate::{Content, Message, Params, Provider, Role, Template};

/// A filled chat message.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatMessage {
    /// Who speaks.
    pub role: Role,
    /// Filled content.
    pub content: ChatContent,
}

/// Filled message content.
#[derive(Debug, Clone, PartialEq)]
pub enum ChatContent {
    /// Plain string.
    Text(String),
    /// Structured parts (TranslateGemma).
    Parts(Vec<ChatPart>),
}

/// A filled TranslateGemma content part.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatPart {
    /// Part type; send as `type`.
    pub kind: &'static str,
    /// Source language code.
    pub source_lang_code: String,
    /// Target language code.
    pub target_lang_code: String,
    /// Text to translate.
    pub text: String,
}

/// Markers that user text must not contain, because a tokenizer may read them as control tokens.
const CONTROL_MARKERS: &[&str] = &[
    "<|",
    "<｜",
    "<start_of_turn>",
    "<end_of_turn>",
    "<s>",
    "</s>",
    "<think>",
    "</think>",
];

/// Values for the three placeholders.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    /// Replaces `[SOURCE_LANGUAGE]`.
    pub source_language: &'a str,
    /// Replaces `[TARGET_LANGUAGE]`.
    pub target_language: &'a str,
    /// Replaces `[INPUT_TEXT]`.
    pub input_text: &'a str,
}

/// Which message set to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Variant {
    /// `messages`, else `raw_prompt`, else `input`.
    #[default]
    Default,
    /// `messages_for_chinese_pairs`.
    ChinesePair,
    /// `messages_baseline`.
    Baseline,
}

/// A ready-to-send prompt.
#[derive(Debug, Clone, PartialEq)]
pub enum Prompt {
    /// Pass through the model's own chat template.
    Chat(Vec<ChatMessage>),
    /// Send to a completions endpoint.
    Raw(String),
    /// Encoder input of a sequence-to-sequence model.
    Seq2Seq(String),
}

/// Replaces all placeholders in a single pass, so inserted values are never expanded again.
fn fill(template: &str, request: Request<'_>) -> String {
    let slots = [
        ("[SOURCE_LANGUAGE]", request.source_language),
        ("[TARGET_LANGUAGE]", request.target_language),
        ("[INPUT_TEXT]", request.input_text),
    ];
    let mut out = String::with_capacity(template.len() + request.input_text.len());
    let mut rest = template;
    while let Some(start) = rest.find('[') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        match slots.iter().find(|(key, _)| rest.starts_with(key)) {
            Some((key, value)) => {
                out.push_str(value);
                rest = &rest[key.len()..];
            }
            None => {
                out.push('[');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn fill_messages(messages: &[Message], request: Request<'_>) -> Vec<ChatMessage> {
    messages
        .iter()
        .map(|message| ChatMessage {
            role: message.role,
            content: match message.content {
                Content::Text(text) => ChatContent::Text(fill(text, request)),
                Content::Parts(parts) => ChatContent::Parts(
                    parts
                        .iter()
                        .map(|part| ChatPart {
                            kind: part.kind,
                            source_lang_code: fill(part.source_lang_code, request),
                            target_lang_code: fill(part.target_lang_code, request),
                            text: fill(part.text, request),
                        })
                        .collect(),
                ),
            },
        })
        .collect()
}

fn check(request: Request<'_>) -> Result<(), RenderError> {
    let values = [
        request.source_language,
        request.target_language,
        request.input_text,
    ];
    let found = CONTROL_MARKERS
        .iter()
        .find(|marker| values.iter().any(|value| value.contains(*marker)));
    match found {
        Some(marker) => Err(RenderError::ControlMarker(marker)),
        None => Ok(()),
    }
}

impl Template {
    fn prompt(&self, variant: Variant, request: Request<'_>) -> Option<Prompt> {
        let chat = |m: &[Message]| (!m.is_empty()).then(|| Prompt::Chat(fill_messages(m, request)));
        match variant {
            Variant::Default => chat(self.messages)
                .or_else(|| self.raw_prompt.map(|p| Prompt::Raw(fill(p, request))))
                .or_else(|| self.input.map(|p| Prompt::Seq2Seq(fill(p, request)))),
            Variant::ChinesePair => chat(self.messages_for_chinese_pairs),
            Variant::Baseline => chat(self.messages_baseline),
        }
    }
}

impl Provider {
    /// Direct GGUF download link, or `None` if no file is listed.
    pub const fn download(self) -> Option<&'static str> {
        self.template().download
    }

    /// The model's default parameters as an owned copy, ready to change.
    /// `None` if nothing was sourced for this model.
    pub const fn params(self) -> Option<Params> {
        self.template().params
    }

    /// Builds the translation prompt.
    ///
    /// Language values are inserted as given; see [`Template::placeholders`].
    ///
    /// # Errors
    /// Fails if a value contains a control marker or the model has no such variant.
    pub fn render(self, variant: Variant, request: Request<'_>) -> Result<Prompt, RenderError> {
        check(request)?;
        self.template()
            .prompt(variant, request)
            .ok_or(RenderError::MissingVariant {
                provider: self,
                variant,
            })
    }

    /// Builds the language detection prompt, or `None` if the model has none.
    ///
    /// # Errors
    /// Fails if the text contains a control marker.
    pub fn render_detect(self, input_text: &str) -> Result<Option<Vec<ChatMessage>>, RenderError> {
        let request = Request {
            source_language: "",
            target_language: "",
            input_text,
        };
        check(request)?;
        let messages = self.template().detect.messages;
        Ok((!messages.is_empty()).then(|| fill_messages(messages, request)))
    }
}


/// Errors from rendering a template.
#[derive(Debug)]
pub enum RenderError {
    /// The model has no prompt for this variant.
    MissingVariant {
        /// Which model.
        provider: Provider,
        /// The requested variant.
        variant: Variant,
    },
    /// A request value contains a model control marker.
    ControlMarker(&'static str),
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingVariant { provider, variant } => {
                write!(f, "{} has no {variant:?} prompt", provider.name())
            }
            Self::ControlMarker(marker) => write!(f, "input contains the control marker {marker}"),
        }
    }
}

impl std::error::Error for RenderError {}