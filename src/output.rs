//! Some backends send reasoning as literal tags inside normal text events.
use crate::Error;

const OPEN: &str = "<think>";
const CLOSE: &str = "</think>";

/// Keep incomplete tag prefixes across chunks and discard hidden text as it
/// arrives. Only the visible answer is retained for the translation cache.
#[derive(Default)]
pub(super) struct VisibleText {
    answer: String,
    pending: String,
    hidden: bool,
}

impl VisibleText {
    pub fn push(&mut self, text: &str) {
        for ch in text.chars() {
            if ch == '<' {
                self.flush_pending();
                self.pending.push(ch);
            } else if self.pending.is_empty() {
                if !self.hidden && (!self.answer.is_empty() || !ch.is_whitespace()) {
                    self.answer.push(ch);
                }
            } else {
                self.pending.push(ch);
                match self.pending.as_str() {
                    OPEN => {
                        self.hidden = true;
                        self.pending.clear();
                    }
                    CLOSE => {
                        self.hidden = false;
                        self.pending.clear();
                    }
                    prefix if OPEN.starts_with(prefix) || CLOSE.starts_with(prefix) => {}
                    _ => self.flush_pending(),
                }
            }
        }
    }

    fn flush_pending(&mut self) {
        if !self.hidden {
            self.answer.push_str(&self.pending);
        }
        self.pending.clear();
    }

    /// Keep trailing whitespace until more text establishes that it is internal.
    pub fn ready(&self) -> &str {
        self.answer.trim_end()
    }

    pub fn finish(mut self) -> Result<String, Error> {
        self.flush_pending();
        self.answer.truncate(self.ready().len());
        if self.hidden || self.answer.is_empty() {
            return Err(Error::TranslateError(
                "model returned no complete translation".into(),
            ));
        }
        Ok(self.answer)
    }
}

pub(super) fn clean(text: &str) -> Result<String, Error> {
    let mut visible = VisibleText::default();
    visible.push(text);
    visible.finish()
}
