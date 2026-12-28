use crate::{Error, Language, Prompt, Provider, VerbaFlow};

impl VerbaFlow {
    /// Identify the input language locally, asking the model when the
    /// statistical detectors are inconclusive and it has a detection prompt.
    /// Returns `None` if undetermined. This does not check translation pairs.
    pub async fn detect_language(&self, text: &str) -> Result<Option<Language>, Error> {
        if text.trim().is_empty() {
            return Err(Error::TranslateError("text is empty".into()));
        }
        let provider = self.engine.provider;
        let messages = provider.render_detect(text)?;
        if !text.chars().any(char::is_alphabetic) {
            return Ok(None);
        }
        if let Some(language) = Language::detect(text) {
            return Ok(Some(language));
        }
        let Some(messages) = messages else {
            return Ok(None);
        };
        let settings = provider.template().detect;
        let mut run = self.run_prompt(Prompt::Chat(messages))?;
        if let Some(limit) = settings.max_new_tokens {
            run = run.max_tokens(u64::from(limit));
        }
        if let Some(temperature) = settings.temperature {
            run = run.temperature(f64::from(temperature));
        }
        let response = run.await?;
        Ok(crate::output::clean(&response.output())
            .ok()
            .and_then(|text| parse_detection(&text)))
    }
}

fn parse_detection(output: &str) -> Option<Language> {
    // Match the entire answer against the registry. Never insert arbitrary
    // generated text into a translation prompt.
    let label = output.trim().trim_matches(['`', '"', '\'', '.']).trim();
    if label.eq_ignore_ascii_case("und") {
        return None;
    }
    Language::parse_from(label)
}

impl Language {
    /// Detect a language without loading a model. Returns `None` if local
    /// detection is inconclusive, including for empty or nonlinguistic input.
    pub fn detect(text: &str) -> Option<Self> {
        if !text.chars().any(char::is_alphabetic) {
            return None;
        }
        let info = whatlang::detect(text)?;
        // Short messages can fall below Whatlang's confidence threshold.
        // Accept a lower-confidence result only with independent agreement.
        if !info.is_reliable()
            && info.lang().code() != whichlang::detect_language(text).three_letter_code()
        {
            return None;
        }
        match info.lang() {
            whatlang::Lang::Cmn => Some(Language::Chinese),
            whatlang::Lang::Pes => Some(Language::Persian),
            lang => Language::parse_from(lang.code()),
        }
    }
}

pub(super) fn source_label(provider: Provider, language: Language) -> Result<&'static str, Error> {
    if let Some(label) = language.provider_value_for_prompt(provider.template().languages, false) {
        return Ok(label);
    }
    use Provider::*;
    match provider {
        // These providers need an exact code. Do not guess scripts or locales.
        Plamo308b | Plamo32b | Plamo331b | Plamo38b | RivaTranslate4b | TranslateGemma4B
        | TranslateGemma12B | TranslateGemma27B => Err(Error::TranslateError(format!(
            "{} has no exact code for {language}. Specify the source code explicitly",
            provider.name()
        ))),
        _ => Ok(language.name()),
    }
}
