/// Convert a provider's static string list to a shared language slice.
/// Bring `Language` into scope at the call site.
///
/// ```text
/// let selected = languages!(self.engine.provider.template().languages);
/// const FIXED: &[Language] = languages!(const CODES);
/// ```
///
/// The default form evaluates its argument once at runtime. Use the explicit
/// const form for constant expressions. For an unknown code the macro panics.
/// Use Language::try_from_codes for a fallible lookup.
#[macro_export]
macro_rules! languages {
    (const $codes:expr $(,)?) => {{
        const __LANGUAGE_CODES: &'static [&'static str] = $codes;
        const __LANGUAGE_VALUES: [Language; __LANGUAGE_CODES.len()] =
            Language::parse_array(__LANGUAGE_CODES);
        const __LANGUAGE_SLICE: &'static [Language] = &__LANGUAGE_VALUES;
        __LANGUAGE_SLICE
    }};
    (runtime $codes:expr $(,)?) => {
        Language::from_codes($codes)
    };
    ($codes:expr $(,)?) => {
        Language::from_codes($codes)
    };
}

// Language identifiers for translation prompts. The registry does not imply
// that every provider supports every language or every translation direction.
#[derive(Debug)]
struct LanguageInfo {
    code: &'static str,
    name: &'static str,
    base: Language,
    flores: Option<&'static str>,
    aliases: &'static [&'static str],
}

macro_rules! define_languages {
    ($($id:ident => ($code:literal, $en:literal, $base:ident,
                     $flores:expr, $aliases:expr)),+ $(,)?) => {
        /// A known language or a specific regional or script variant.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Language {
            $($id),+
        }

        impl Language {
            /// All registered languages in alphabetical order.
            pub const ALL: &'static [Self] = &[$(Self::$id),+];

            const fn info(self) -> &'static LanguageInfo {
                match self {
                    $(Self::$id => &LanguageInfo {
                        code: $code,
                        name: $en,
                        base: Self::$base,
                        flores: $flores,
                        aliases: &$aliases,
                    }),+
                }
            }
        }
    };
}

// Identifier => (canonical code, English name, base, FLORES tag, aliases).
// zh-TR is a provider-specific spelling for Traditional Chinese in Hy-MT.
define_languages! {
    Abkhazian => ("ab", "Abkhazian", Abkhazian, None, ["abk"]),
    Afar => ("aa", "Afar", Afar, None, ["aar"]),
    Afrikaans => ("af", "Afrikaans", Afrikaans, None, ["afr"]),
    Akan => ("ak", "Akan", Akan, None, ["aka"]),
    Albanian => ("sq", "Albanian", Albanian, None, ["sqi", "alb"]),
    Amharic => ("am", "Amharic", Amharic, None, ["amh"]),
    Arabic => ("ar", "Arabic", Arabic, Some("arb_Arab"), ["ara"]),
    Aragonese => ("an", "Aragonese", Aragonese, None, ["arg"]),
    Armenian => ("hy", "Armenian", Armenian, None, ["hye", "arm"]),
    Assamese => ("as", "Assamese", Assamese, None, ["asm"]),
    Avaric => ("av", "Avaric", Avaric, None, ["ava"]),
    Avestan => ("ae", "Avestan", Avestan, None, ["ave"]),
    Aymara => ("ay", "Aymara", Aymara, None, ["aym"]),
    Azerbaijani => ("az", "Azerbaijani", Azerbaijani, None, ["aze"]),
    Bambara => ("bm", "Bambara", Bambara, None, ["bam"]),
    Bashkir => ("ba", "Bashkir", Bashkir, None, ["bak"]),
    Basque => ("eu", "Basque", Basque, None, ["eus", "baq"]),
    Belarusian => ("be", "Belarusian", Belarusian, None, ["bel"]),
    Bengali => ("bn", "Bengali", Bengali, Some("ben_Beng"), ["ben", "Bangla"]),
    Bihari => ("bh", "Bihari", Bihari, None, ["bih"]),
    Bislama => ("bi", "Bislama", Bislama, None, ["bis"]),
    Bosnian => ("bs", "Bosnian", Bosnian, None, ["bos"]),
    Breton => ("br", "Breton", Breton, None, ["bre"]),
    Bulgarian => ("bg", "Bulgarian", Bulgarian, Some("bul_Cyrl"), ["bul"]),
    Burmese => ("my", "Burmese", Burmese, None, ["mya", "bur"]),
    Cantonese => ("yue", "Cantonese", Cantonese, None, []),
    Catalan => ("ca", "Catalan", Catalan, None, ["cat"]),
    Cebuano => ("ceb", "Cebuano", Cebuano, None, []),
    CentralKurdish => ("ckb", "Central Kurdish", CentralKurdish, None, ["Sorani"]),
    Chamorro => ("ch", "Chamorro", Chamorro, None, ["cha"]),
    Chechen => ("ce", "Chechen", Chechen, None, ["che"]),
    Chinese => ("zh", "Chinese", Chinese, None, ["zho", "chi"]),
    ChineseChina => ("zh-CN", "Chinese (China)", Chinese, None, []),
    ChineseSimplified => ("zh-Hans", "Chinese (Simplified)", Chinese, Some("zho_Hans"), ["Simplified Chinese"]),
    ChineseTaiwan => ("zh-TW", "Chinese (Taiwan)", Chinese, None, []),
    ChineseTraditional => ("zh-Hant", "Chinese (Traditional)", Chinese, Some("zho_Hant"), ["zh-TR", "Traditional Chinese"]),
    ChurchSlavic => ("cu", "Church Slavic", ChurchSlavic, None, ["chu"]),
    Chuvash => ("cv", "Chuvash", Chuvash, None, ["chv"]),
    Cornish => ("kw", "Cornish", Cornish, None, ["cor"]),
    Corsican => ("co", "Corsican", Corsican, None, ["cos"]),
    Cree => ("cr", "Cree", Cree, None, ["cre"]),
    Croatian => ("hr", "Croatian", Croatian, None, ["hrv"]),
    Czech => ("cs", "Czech", Czech, Some("ces_Latn"), ["ces", "cze"]),
    Danish => ("da", "Danish", Danish, Some("dan_Latn"), ["dan"]),
    Divehi => ("dv", "Divehi", Divehi, None, ["div"]),
    Dutch => ("nl", "Dutch", Dutch, Some("nld_Latn"), ["nld", "dut"]),
    Dzongkha => ("dz", "Dzongkha", Dzongkha, None, ["dzo"]),
    English => ("en", "English", English, Some("eng_Latn"), ["eng", "en-US", "en-GB"]),
    Esperanto => ("eo", "Esperanto", Esperanto, None, ["epo"]),
    Estonian => ("et", "Estonian", Estonian, None, ["est"]),
    Ewe => ("ee", "Ewe", Ewe, None, []),
    Faroese => ("fo", "Faroese", Faroese, None, ["fao"]),
    Fijian => ("fj", "Fijian", Fijian, None, ["fij"]),
    Filipino => ("fil", "Filipino", Filipino, None, []),
    Finnish => ("fi", "Finnish", Finnish, Some("fin_Latn"), ["fin"]),
    French => ("fr", "French", French, Some("fra_Latn"), ["fra", "fre", "fr-FR"]),
    Fula => ("ff", "Fula", Fula, None, ["ful"]),
    Galician => ("gl", "Galician", Galician, None, ["glg"]),
    Ganda => ("lg", "Ganda", Ganda, None, ["lug"]),
    Georgian => ("ka", "Georgian", Georgian, None, ["kat", "geo"]),
    German => ("de", "German", German, Some("deu_Latn"), ["deu", "ger", "de-DE"]),
    Greek => ("el", "Greek", Greek, Some("ell_Grek"), ["ell", "gre"]),
    Guarani => ("gn", "Guarani", Guarani, None, ["grn"]),
    Gujarati => ("gu", "Gujarati", Gujarati, None, ["guj"]),
    HaitianCreole => ("ht", "Haitian Creole", HaitianCreole, None, ["hat"]),
    Hausa => ("ha", "Hausa", Hausa, None, ["hau"]),
    Hebrew => ("he", "Hebrew", Hebrew, Some("heb_Hebr"), ["heb", "iw"]),
    Herero => ("hz", "Herero", Herero, None, ["her"]),
    Hindi => ("hi", "Hindi", Hindi, Some("hin_Deva"), ["hin"]),
    HiriMotu => ("ho", "Hiri Motu", HiriMotu, None, ["hmo"]),
    Hungarian => ("hu", "Hungarian", Hungarian, Some("hun_Latn"), ["hun"]),
    Icelandic => ("is", "Icelandic", Icelandic, None, ["isl", "ice"]),
    Ido => ("io", "Ido", Ido, None, []),
    Igbo => ("ig", "Igbo", Igbo, None, ["ibo"]),
    Indonesian => ("id", "Indonesian", Indonesian, Some("ind_Latn"), ["ind", "in"]),
    Interlingua => ("ia", "Interlingua", Interlingua, None, ["ina"]),
    Interlingue => ("ie", "Interlingue", Interlingue, None, ["ile"]),
    Inuktitut => ("iu", "Inuktitut", Inuktitut, None, ["iku"]),
    Inupiaq => ("ik", "Inupiaq", Inupiaq, None, ["ipk"]),
    Irish => ("ga", "Irish", Irish, None, ["gle"]),
    Italian => ("it", "Italian", Italian, Some("ita_Latn"), ["ita", "it-IT"]),
    Japanese => ("ja", "Japanese", Japanese, Some("jpn_Jpan"), ["jpn", "ja-JP"]),
    Javanese => ("jv", "Javanese", Javanese, None, ["jav"]),
    Kalaallisut => ("kl", "Kalaallisut", Kalaallisut, None, ["kal"]),
    Kannada => ("kn", "Kannada", Kannada, None, ["kan"]),
    Kanuri => ("kr", "Kanuri", Kanuri, None, ["kau"]),
    Kashmiri => ("ks", "Kashmiri", Kashmiri, None, ["kas"]),
    Kazakh => ("kk", "Kazakh", Kazakh, None, ["kaz"]),
    KazakhCyrillic => ("kk-Cyrl", "Kazakh (Cyrillic)", Kazakh, None, []),
    Khmer => ("km", "Khmer", Khmer, None, ["khm"]),
    Kikuyu => ("ki", "Kikuyu", Kikuyu, None, ["kik"]),
    Kinyarwanda => ("rw", "Kinyarwanda", Kinyarwanda, None, ["kin"]),
    Komi => ("kv", "Komi", Komi, None, ["kom"]),
    Kongo => ("kg", "Kongo", Kongo, None, ["kon"]),
    Korean => ("ko", "Korean", Korean, Some("kor_Hang"), ["kor", "ko-KR"]),
    Kuanyama => ("kj", "Kuanyama", Kuanyama, None, ["kua"]),
    Kurdish => ("ku", "Kurdish", Kurdish, None, ["kur"]),
    Kyrgyz => ("ky", "Kyrgyz", Kyrgyz, None, ["kir"]),
    Lao => ("lo", "Lao", Lao, None, []),
    Latin => ("la", "Latin", Latin, None, ["lat"]),
    Latvian => ("lv", "Latvian", Latvian, None, ["lav"]),
    Limburgish => ("li", "Limburgish", Limburgish, None, ["lim"]),
    Lingala => ("ln", "Lingala", Lingala, None, ["lin"]),
    Lithuanian => ("lt", "Lithuanian", Lithuanian, None, ["lit"]),
    LubaKatanga => ("lu", "Luba-Katanga", LubaKatanga, None, ["lub"]),
    Luxembourgish => ("lb", "Luxembourgish", Luxembourgish, None, ["ltz"]),
    Macedonian => ("mk", "Macedonian", Macedonian, None, ["mkd", "mac"]),
    Malagasy => ("mg", "Malagasy", Malagasy, None, ["mlg"]),
    Malay => ("ms", "Malay", Malay, Some("zsm_Latn"), ["msa", "may"]),
    Malayalam => ("ml", "Malayalam", Malayalam, None, ["mal"]),
    Maltese => ("mt", "Maltese", Maltese, None, ["mlt"]),
    Manx => ("gv", "Manx", Manx, None, ["glv"]),
    Maori => ("mi", "Māori", Maori, None, ["mri", "mao", "Maori"]),
    Marathi => ("mr", "Marathi", Marathi, None, ["mar"]),
    Marshallese => ("mh", "Marshallese", Marshallese, None, ["mah"]),
    Mongolian => ("mn", "Mongolian", Mongolian, None, ["mon"]),
    MongolianCyrillic => ("mn-Cyrl", "Mongolian (Cyrillic)", Mongolian, None, []),
    Nauru => ("na", "Nauru", Nauru, None, ["nau"]),
    Navajo => ("nv", "Navajo", Navajo, None, ["nav"]),
    Ndonga => ("ng", "Ndonga", Ndonga, None, ["ndo"]),
    Nepali => ("ne", "Nepali", Nepali, None, ["nep"]),
    NorthNdebele => ("nd", "North Ndebele", NorthNdebele, None, ["nde"]),
    NorthernSami => ("se", "Northern Sami", NorthernSami, None, ["sme"]),
    Norwegian => ("no", "Norwegian", Norwegian, None, ["nor"]),
    NorwegianBokmal => ("nb", "Norwegian Bokmål", NorwegianBokmal, Some("nob_Latn"), ["nob", "Norwegian Bokmal", "Norwegian (Bokmål)"]),
    NorwegianNynorsk => ("nn", "Norwegian Nynorsk", NorwegianNynorsk, None, ["nno", "Norwegian (Nynorsk)"]),
    Nyanja => ("ny", "Nyanja", Nyanja, None, ["nya"]),
    Occitan => ("oc", "Occitan", Occitan, None, ["oci"]),
    Odia => ("or", "Odia", Odia, None, ["ori", "Oriya"]),
    Ojibwa => ("oj", "Ojibwa", Ojibwa, None, ["oji"]),
    Oromo => ("om", "Oromo", Oromo, None, ["orm"]),
    Ossetic => ("os", "Ossetic", Ossetic, None, ["oss"]),
    Pali => ("pi", "Pali", Pali, None, ["pli"]),
    Pashto => ("ps", "Pashto", Pashto, None, ["pus"]),
    Persian => ("fa", "Persian", Persian, Some("pes_Arab"), ["fas", "per", "Farsi"]),
    Polish => ("pl", "Polish", Polish, Some("pol_Latn"), ["pol"]),
    Portuguese => ("pt", "Portuguese", Portuguese, Some("por_Latn"), ["por"]),
    PortugueseBrazil => ("pt-BR", "Portuguese (Brazil)", Portuguese, None, ["Brazilian Portuguese", "Portuguese (Brazilian)"]),
    PortuguesePortugal => ("pt-PT", "Portuguese (Portugal)", Portuguese, None, []),
    Punjabi => ("pa", "Punjabi", Punjabi, None, ["pan"]),
    Quechua => ("qu", "Quechua", Quechua, None, ["que"]),
    Romanian => ("ro", "Romanian", Romanian, Some("ron_Latn"), ["ron", "rum"]),
    Romansh => ("rm", "Romansh", Romansh, None, ["roh"]),
    Rundi => ("rn", "Rundi", Rundi, None, ["run"]),
    Russian => ("ru", "Russian", Russian, Some("rus_Cyrl"), ["rus"]),
    Samoan => ("sm", "Samoan", Samoan, None, ["smo"]),
    Sango => ("sg", "Sango", Sango, None, ["sag"]),
    Sanskrit => ("sa", "Sanskrit", Sanskrit, None, ["san"]),
    Sardinian => ("sc", "Sardinian", Sardinian, None, ["srd"]),
    ScottishGaelic => ("gd", "Scottish Gaelic", ScottishGaelic, None, ["gla"]),
    Serbian => ("sr", "Serbian", Serbian, None, ["srp"]),
    Shona => ("sn", "Shona", Shona, None, ["sna"]),
    SichuanYi => ("ii", "Sichuan Yi", SichuanYi, None, ["iii"]),
    Sindhi => ("sd", "Sindhi", Sindhi, None, ["snd"]),
    Sinhala => ("si", "Sinhala", Sinhala, None, ["sin"]),
    Slovak => ("sk", "Slovak", Slovak, None, ["slk", "slo"]),
    Slovenian => ("sl", "Slovenian", Slovenian, None, ["slv"]),
    Somali => ("so", "Somali", Somali, None, ["som"]),
    SouthNdebele => ("nr", "South Ndebele", SouthNdebele, None, ["nbl"]),
    SouthernSotho => ("st", "Southern Sotho", SouthernSotho, None, ["sot"]),
    Spanish => ("es", "Spanish", Spanish, Some("spa_Latn"), ["spa"]),
    SpanishLatinAmerica => ("es-419", "Spanish (Latin America)", Spanish, None, ["Latin American Spanish"]),
    SpanishSpain => ("es-ES", "Spanish (Spain)", Spanish, None, []),
    SpanishUnitedStates => ("es-US", "Spanish (United States)", Spanish, None, []),
    Sundanese => ("su", "Sundanese", Sundanese, None, ["sun"]),
    Swahili => ("sw", "Swahili", Swahili, Some("swh_Latn"), ["swa"]),
    Swati => ("ss", "Swati", Swati, None, ["ssw"]),
    Swedish => ("sv", "Swedish", Swedish, Some("swe_Latn"), ["swe"]),
    Tagalog => ("tl", "Tagalog", Tagalog, None, ["tgl"]),
    Tahitian => ("ty", "Tahitian", Tahitian, None, ["tah"]),
    Tajik => ("tg", "Tajik", Tajik, None, ["tgk"]),
    Tamil => ("ta", "Tamil", Tamil, Some("tam_Taml"), ["tam"]),
    Tatar => ("tt", "Tatar", Tatar, None, ["tat"]),
    Telugu => ("te", "Telugu", Telugu, None, ["tel"]),
    Thai => ("th", "Thai", Thai, Some("tha_Thai"), ["tha"]),
    Tibetan => ("bo", "Tibetan", Tibetan, None, ["bod", "tib"]),
    Tigrinya => ("ti", "Tigrinya", Tigrinya, None, ["tir"]),
    Tongan => ("to", "Tongan", Tongan, None, ["ton"]),
    Tsonga => ("ts", "Tsonga", Tsonga, None, ["tso"]),
    Tswana => ("tn", "Tswana", Tswana, None, ["tsn"]),
    Turkish => ("tr", "Turkish", Turkish, Some("tur_Latn"), ["tur"]),
    Turkmen => ("tk", "Turkmen", Turkmen, None, ["tuk"]),
    Twi => ("tw", "Twi", Twi, None, []),
    Ukrainian => ("uk", "Ukrainian", Ukrainian, Some("ukr_Cyrl"), ["ukr"]),
    Urdu => ("ur", "Urdu", Urdu, Some("urd_Arab"), ["urd"]),
    Uyghur => ("ug", "Uyghur", Uyghur, None, ["uig", "Uighur"]),
    Uzbek => ("uz", "Uzbek", Uzbek, None, ["uzb"]),
    Venda => ("ve", "Venda", Venda, None, ["ven"]),
    Vietnamese => ("vi", "Vietnamese", Vietnamese, Some("vie_Latn"), ["vie"]),
    Volapuk => ("vo", "Volapük", Volapuk, None, ["vol", "Volapuk"]),
    Walloon => ("wa", "Walloon", Walloon, None, ["wln"]),
    Waray => ("war", "Waray", Waray, None, []),
    Welsh => ("cy", "Welsh", Welsh, None, ["cym", "wel"]),
    WesternFrisian => ("fy", "Western Frisian", WesternFrisian, None, ["fry"]),
    Wolof => ("wo", "Wolof", Wolof, None, ["wol"]),
    Xhosa => ("xh", "Xhosa", Xhosa, None, ["xho"]),
    Yiddish => ("yi", "Yiddish", Yiddish, None, ["yid", "ji"]),
    Yoruba => ("yo", "Yoruba", Yoruba, None, ["yor"]),
    Zhuang => ("za", "Zhuang", Zhuang, None, ["zha"]),
    Zulu => ("zu", "Zulu", Zulu, None, ["zul"]),
}

impl Language {
    /// Parse a code, registered alias, FLORES tag, or English name.
    /// Outer whitespace, ASCII case and hyphen/underscore differences are ignored.
    /// Unknown codes, including "und", return None. Use parse_pair for directions.
    pub fn parse_from(input: &str) -> Option<Self> {
        Self::lookup(input.trim())
    }

    // Use the same registry for runtime parsing and constant evaluation.
    const fn matches_label(input: &str, label: &str) -> bool {
        let a = input.as_bytes();
        let b = label.as_bytes();
        if a.len() != b.len() {
            return false;
        }
        let mut i = 0;
        while i < a.len() {
            if a[i].to_ascii_lowercase() != b[i].to_ascii_lowercase()
                && !matches!((a[i], b[i]), (b'-', b'_') | (b'_', b'-'))
            {
                return false;
            }
            i += 1;
        }
        true
    }

    const fn lookup(input: &str) -> Option<Self> {
        let mut i = 0;
        while i < Self::ALL.len() {
            let lang = Self::ALL[i];
            let item = lang.info();
            if Self::matches_label(input, item.code) || Self::matches_label(input, item.name) {
                return Some(lang);
            }
            if let Some(tag) = item.flores {
                if Self::matches_label(input, tag) {
                    return Some(lang);
                }
            }
            let mut j = 0;
            while j < item.aliases.len() {
                if Self::matches_label(input, item.aliases[j]) {
                    return Some(lang);
                }
                j += 1;
            }
            i += 1;
        }
        None
    }

    /// Return the shared list for a provider selected at runtime.
    /// Panics if a label is neither a registered language nor a fixed pair.
    pub fn from_codes(codes: &'static [&'static str]) -> &'static [Self] {
        Self::try_from_codes(codes).expect("unknown language code or name in provider")
    }

    /// Convert each distinct static provider list once, preserving order and duplicates.
    /// A fixed direction contributes its source followed by its target.
    /// Only use for a bounded set of static lists. Successful results are retained
    /// for the lifetime of the process so references survive cache growth.
    pub fn try_from_codes(
        codes: &'static [&'static str],
    ) -> Result<&'static [Self], ParseLanguageError> {
        use std::collections::HashMap;
        use std::sync::{Mutex, OnceLock};

        type Cache = HashMap<&'static [&'static str], &'static [Language]>;
        static LISTS: OnceLock<Mutex<Cache>> = OnceLock::new();

        if codes.is_empty() {
            return Ok(&[]);
        }
        let lists = LISTS.get_or_init(|| Mutex::new(HashMap::new()));
        let mut lists = lists.lock().unwrap_or_else(|err| err.into_inner());
        if let Some(&existing) = lists.get(&codes) {
            return Ok(existing);
        }

        let mut parsed = Vec::with_capacity(codes.len());
        for &code in codes {
            if let Some(lang) = Self::parse_from(code) {
                parsed.push(lang);
            } else if let Some((source, target)) = Self::parse_pair(code) {
                parsed.push(source);
                parsed.push(target);
            } else {
                return Err(ParseLanguageError);
            }
        }

        // The lock prevents two threads from retaining the same list twice.
        let result: &'static [Language] = Box::leak(parsed.into_boxed_slice());
        lists.insert(codes, result);
        Ok(result)
    }

    /// Convert a fixed number of codes, trimming surrounding ASCII whitespace.
    /// Panics if N differs from the slice length or any code is unknown.
    /// languages!(const CODES) infers N. Use from_codes for fixed directions.
    pub const fn parse_array<const N: usize>(codes: &[&str]) -> [Self; N] {
        assert!(codes.len() == N, "language array length mismatch");
        let mut output = [Self::ALL[0]; N];
        let mut i = 0;
        while i < N {
            output[i] = match Self::lookup(codes[i].trim_ascii()) {
                Some(lang) => lang,
                None => panic!("unknown language code or name in languages!"),
            };
            i += 1;
        }
        output
    }

    /// Parse a fixed source and target such as "ja -> zh".
    pub fn parse_pair(input: &str) -> Option<(Self, Self)> {
        let (src, dst) = input.split_once("->").or_else(|| input.split_once('→'))?;
        Some((Self::parse_from(src)?, Self::parse_from(dst)?))
    }

    /// Canonical code, preserving any registered script or region.
    pub const fn code(self) -> &'static str {
        self.info().code
    }

    /// Canonical code as a borrowed string. For a display label use name().
    pub const fn as_str(self) -> &'static str {
        self.code()
    }

    /// English display name. Use to_string() for an owned String.
    pub const fn name(self) -> &'static str {
        self.info().name
    }

    /// Remove region or script qualifiers without merging distinct languages.
    pub const fn base(self) -> Self {
        self.info().base
    }

    /// Return a two-letter base code where one exists.
    pub const fn iso_639_1(self) -> Option<&'static str> {
        let code = self.base().code();
        if code.len() == 2 { Some(code) } else { None }
    }

    /// FLORES tag when explicitly listed in the NLLB provider.
    pub const fn flores_code(self) -> Option<&'static str> {
        self.info().flores
    }

    /// Whether this is Chinese or a zh locale. Cantonese (yue) is separate.
    pub const fn is_chinese(self) -> bool {
        matches!(self.base(), Self::Chinese)
    }

    /// Recover the provider's original spelling without changing its language list.
    /// Exact variant matching prevents silently substituting another locale.
    pub fn provider_value<'a>(self, languages: &[&'a str]) -> Option<&'a str> {
        languages.iter().copied().find(|s| Self::parse_from(s) == Some(self))
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParseLanguageError;

impl std::fmt::Display for ParseLanguageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("unknown language code or name")
    }
}

impl std::error::Error for ParseLanguageError {}

impl std::str::FromStr for Language {
    type Err = ParseLanguageError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse_from(input).ok_or(ParseLanguageError)
    }
}

impl std::convert::TryFrom<&str> for Language {
    type Error = ParseLanguageError;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        input.parse()
    }
}

#[cfg(test)]
mod language_tests {
    use super::Language;

    #[test]
    fn converts_static_slices() {
        const CODES: &'static [&'static str] = &[" en ", "deu_Latn", "pt_br", "en"];
        const PARSED: &'static [Language] = languages!(const CODES);
        const NAMES: &[&str] = &["Chinese (Traditional)", "ja"];
        static FROM_NAMES: &[Language] = languages!(const NAMES);
        const EMPTY: &[Language] = languages!(const &[]);
        assert_eq!(PARSED, &[Language::English, Language::German,
                            Language::PortugueseBrazil, Language::English]);
        assert_eq!(FROM_NAMES, &[Language::ChineseTraditional, Language::Japanese]);
        assert_eq!(languages!(&["de", "zh-TR"],), &[Language::German, Language::ChineseTraditional]);
        assert!(EMPTY.is_empty());
    }

    #[test]
    fn selects_different_providers_at_the_same_call_site() {
        struct Template {
            languages: &'static [&'static str],
        }
        struct Engine {
            provider: Template,
        }
        impl Template {
            fn template(&self) -> &Self {
                self
            }
        }
        struct Client {
            engine: Engine,
        }
        impl Client {
            fn languages(&self) -> &'static [Language] {
                languages!(self.engine.provider.template().languages)
            }
        }

        let mut client = Client {
            engine: Engine { provider: Template { languages: &["en", "de"] } },
        };
        let first = client.languages();
        assert_eq!(first, &[Language::English, Language::German]);
        client.engine.provider.languages = &["ja -> zh"];
        assert_eq!(client.languages(), &[Language::Japanese, Language::Chinese]);
        client.engine.provider.languages = &["en", "de"];
        assert!(std::ptr::eq(first, client.languages()));
        assert!(Language::try_from_codes(&["en", "unknown"]).is_err());
        assert!(languages!(&[]).is_empty());
    }

    #[test]
    fn converts_local_slices() {
        let codes: &'static [&'static str] = &["ja", "en", "ja"];
        let langs: &[Language] = languages!(runtime codes);
        assert_eq!(langs, &[Language::Japanese, Language::English, Language::Japanese]);
    }

    #[test]
    #[should_panic(expected = "unknown language code or name")]
    fn rejects_unknown_codes() {
        let _ = Language::parse_array::<2>(&["en", "not-a-language"]);
    }

    #[test]
    fn registry_round_trips() {
        for &lang in Language::ALL {
            for s in [lang.code(), lang.name()] {
                assert_eq!(Language::parse_from(s), Some(lang), "{}", s);
            }
            for &alias in lang.info().aliases {
                assert_eq!(Language::parse_from(alias), Some(lang), "{}", alias);
            }
            if let Some(tag) = lang.flores_code() {
                assert_eq!(Language::parse_from(tag), Some(lang));
            }
            assert_eq!(lang.base().base(), lang.base());
            assert_eq!(lang.to_string(), lang.name());
        }
    }

    #[test]
    fn handles_provider_spellings() {
        assert_eq!(" DEU-latn ".parse::<Language>(), Ok(Language::German));
        assert_eq!(Language::English.provider_value(&["eng_Latn"]), Some("eng_Latn"));
        assert_eq!(Language::parse_from("zh-TR"), Some(Language::ChineseTraditional));
        assert_eq!(Language::ChineseTraditional.flores_code(), Some("zho_Hant"));
        assert!(Language::ChineseSimplified.is_chinese());
        assert_eq!(Language::Cantonese.iso_639_1(), None);
        let brazil = Language::parse_from(" PT_br ").unwrap();
        assert_eq!(brazil.code(), "pt-BR");
        assert_eq!(brazil.base(), Language::Portuguese);
        assert_eq!(brazil.provider_value(&["pt-PT", "pt-br"]), Some("pt-br"));
        assert_eq!(brazil.provider_value(&["pt-PT"]), None);
    }

    #[test]
    fn separates_directions_and_rejects_bad_input() {
        assert_eq!(Language::parse_pair("ja -> zh"), Some((Language::Japanese, Language::Chinese)));
        assert_eq!(Language::parse_pair("en -> invalid"), None);
        for bad in ["", "  ", "und", "zz", "en-XYZ", "ja -> zh", "zho_Latn"] {
            assert!(bad.parse::<Language>().is_err());
        }
    }
}
