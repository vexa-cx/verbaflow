/// Convert a provider's static string list to a shared language slice.
/// Bring `Language` into scope at the call site.
///
/// ```text
/// let selected = languages!(self.engine.provider.template().languages);
/// const FIXED: &[Language] = languages!(const CODES);
/// ```
///
/// The default form evaluates its argument once at runtime. Use the explicit
/// const form for constant expressions. Runtime lists skip unrecognized entries.
/// Use `Language::try_from_codes` if every entry must be valid. The const form
/// rejects unknown input at compile time instead of changing the array length.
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

            // These tables and the fieldless enum share one declaration order.
            const INFO: &'static [LanguageInfo] = &[
                $(LanguageInfo {
                    code: $code,
                    name: $en,
                    base: Self::$base,
                    flores: $flores,
                    aliases: &$aliases,
                }),+
            ];

            const fn info(self) -> &'static LanguageInfo {
                &Self::INFO[self as usize]
            }
        }
    };
}

// Identifier => (canonical code, English name, base, FLORES tag, aliases).
// zh-TR is a provider-specific spelling for Traditional Chinese in Hy-MT.
define_languages! {
    Abkhazian => ("ab", "Abkhazian", Abkhazian, None, ["abk"]),
    Acehnese => ("ace", "Acehnese", Acehnese, Some("ace_Latn"), ["Achinese", "Acehnese (Latin)"]),
    AcehneseArabic => ("ace-Arab", "Acehnese (Arabic)", Acehnese, Some("ace_Arab"), []),
    Acholi => ("ach", "Acholi", Acholi, None, ["Acoli"]),
    Adangme => ("ada", "Adangme", Adangme, None, []),
    Adhola => ("adh", "Adhola", Adhola, None, []),
    Adyghe => ("ady", "Adyghe", Adyghe, None, []),
    Afar => ("aa", "Afar", Afar, None, ["aar"]),
    AfarDjibouti => ("aa-DJ", "Afar (Djibouti)", Afar, None, []),
    AfarEritrea => ("aa-ER", "Afar (Eritrea)", Afar, None, []),
    Afrikaans => ("af", "Afrikaans", Afrikaans, Some("afr_Latn"), ["afr", "南非荷兰语"]),
    AfrikaansNamibia => ("af-NA", "Afrikaans (Namibia)", Afrikaans, None, []),
    Aguaruna => ("agr", "Aguaruna", Aguaruna, None, []),
    AgusanManobo => ("msm", "Agusan Manobo", AgusanManobo, None, []),
    Ahirani => ("ahr", "Ahirani", Ahirani, None, []),
    Akan => ("ak", "Akan", Akan, Some("aka_Latn"), ["aka"]),
    Akha => ("ahk", "Akha", Akha, None, []),
    Albanian => ("sq", "Albanian", Albanian, None, ["sqi", "alb", "阿尔巴尼亚语"]),
    AlbanianKosovo => ("sq-XK", "Albanian (Kosovo)", Albanian, None, []),
    AlbanianNorthMacedonia => ("sq-MK", "Albanian (North Macedonia)", Albanian, None, []),
    AlgerianArabic => ("arq", "Algerian Arabic", AlgerianArabic, None, []),
    Alur => ("alz", "Alur", Alur, None, []),
    Ambulas => ("abt", "Ambulas", Ambulas, None, []),
    Amharic => ("am", "Amharic", Amharic, Some("amh_Ethi"), ["amh", "阿姆哈拉语"]),
    AncientGreek => ("grc", "Ancient Greek", AncientGreek, None, ["Ancient Greek (to 1453)"]),
    Angika => ("anp", "Angika", Angika, None, ["昂加语"]),
    Arabic => ("ar", "Arabic", Arabic, Some("arb_Arab"), ["ara", "arb", "Standard Arabic", "Modern Standard Arabic", "阿拉伯语"]),
    ArabicAlgeria => ("ar-DZ", "Arabic (Algeria)", Arabic, None, []),
    ArabicBahrain => ("ar-BH", "Arabic (Bahrain)", Arabic, None, []),
    ArabicChad => ("ar-TD", "Arabic (Chad)", Arabic, None, []),
    ArabicComoros => ("ar-KM", "Arabic (Comoros)", Arabic, None, []),
    ArabicDjibouti => ("ar-DJ", "Arabic (Djibouti)", Arabic, None, []),
    ArabicEgypt => ("ar-EG", "Arabic (Egypt)", Arabic, None, []),
    ArabicEritrea => ("ar-ER", "Arabic (Eritrea)", Arabic, None, []),
    ArabicIraq => ("ar-IQ", "Arabic (Iraq)", Arabic, None, []),
    ArabicIsrael => ("ar-IL", "Arabic (Israel)", Arabic, None, []),
    ArabicJordan => ("ar-JO", "Arabic (Jordan)", Arabic, None, []),
    ArabicKuwait => ("ar-KW", "Arabic (Kuwait)", Arabic, None, []),
    ArabicLebanon => ("ar-LB", "Arabic (Lebanon)", Arabic, None, []),
    ArabicLibya => ("ar-LY", "Arabic (Libya)", Arabic, None, []),
    ArabicMauritania => ("ar-MR", "Arabic (Mauritania)", Arabic, None, []),
    ArabicMorocco => ("ar-MA", "Arabic (Morocco)", Arabic, None, []),
    ArabicOman => ("ar-OM", "Arabic (Oman)", Arabic, None, []),
    ArabicPalestinianTerritories => ("ar-PS", "Arabic (Palestinian Territories)", Arabic, None, []),
    ArabicQatar => ("ar-QA", "Arabic (Qatar)", Arabic, None, []),
    ArabicSaudiArabia => ("ar-SA", "Arabic (Saudi Arabia)", Arabic, None, []),
    ArabicSomalia => ("ar-SO", "Arabic (Somalia)", Arabic, None, []),
    ArabicSouthSudan => ("ar-SS", "Arabic (South Sudan)", Arabic, None, []),
    ArabicSudan => ("ar-SD", "Arabic (Sudan)", Arabic, None, []),
    ArabicSyria => ("ar-SY", "Arabic (Syria)", Arabic, None, []),
    ArabicTunisia => ("ar-TN", "Arabic (Tunisia)", Arabic, None, []),
    ArabicUnitedArabEmirates => ("ar-AE", "Arabic (United Arab Emirates)", Arabic, None, []),
    ArabicWesternSahara => ("ar-EH", "Arabic (Western Sahara)", Arabic, None, []),
    ArabicYemen => ("ar-YE", "Arabic (Yemen)", Arabic, None, []),
    Aragonese => ("an", "Aragonese", Aragonese, None, ["arg"]),
    Armenian => ("hy", "Armenian", Armenian, Some("hye_Armn"), ["hye", "arm", "亚美尼亚语"]),
    Arpitan => ("frp", "Arpitan", Arpitan, None, []),
    Ashaninka => ("cni", "Asháninka", Ashaninka, None, []),
    Assamese => ("as", "Assamese", Assamese, Some("asm_Beng"), ["asm", "阿萨姆语"]),
    Asturian => ("ast", "Asturian", Asturian, Some("ast_Latn"), ["阿斯图里亚斯语"]),
    Avaric => ("av", "Avaric", Avaric, None, ["ava"]),
    Avestan => ("ae", "Avestan", Avestan, None, ["ave"]),
    AwaCuaiquer => ("kwi", "Awa-Cuaiquer", AwaCuaiquer, None, []),
    Awadhi => ("awa", "Awadhi", Awadhi, Some("awa_Deva"), []),
    AyacuchoQuechua => ("quy", "Ayacucho Quechua", AyacuchoQuechua, Some("quy_Latn"), []),
    Aymara => ("ay", "Aymara", Aymara, None, ["aym"]),
    Azerbaijani => ("az", "Azerbaijani", Azerbaijani, None, ["aze", "阿塞拜疆语"]),
    AzerbaijaniArabic => ("az-Arab", "Azerbaijani (Arabic)", Azerbaijani, None, []),
    AzerbaijaniArabicIraq => ("az-Arab-IQ", "Azerbaijani (Arabic, Iraq)", Azerbaijani, None, []),
    AzerbaijaniArabicTurkiye => ("az-Arab-TR", "Azerbaijani (Arabic, Türkiye)", Azerbaijani, None, []),
    AzerbaijaniCyrillic => ("az-Cyrl", "Azerbaijani (Cyrillic)", Azerbaijani, None, []),
    AzerbaijaniLatin => ("az-Latn", "Azerbaijani (Latin)", Azerbaijani, None, []),
    Bagheli => ("bfy", "Bagheli", Bagheli, None, []),
    Bagri => ("bgq", "Bagri", Bagri, None, []),
    Balinese => ("ban", "Balinese", Balinese, Some("ban_Latn"), []),
    Bambara => ("bm", "Bambara", Bambara, Some("bam_Latn"), ["bam"]),
    BambaraNKo => ("bm-Nkoo", "Bambara (N’Ko)", Bambara, None, []),
    Banggai => ("bgz", "Banggai", Banggai, None, []),
    BanglaIndia => ("bn-IN", "Bangla (India)", Bengali, None, []),
    Banjar => ("bjn", "Banjar", Banjar, Some("bjn_Latn"), ["Banjar (Latin)"]),
    BanjarArabic => ("bjn-Arab", "Banjar (Arabic)", Banjar, Some("bjn_Arab"), []),
    Baoule => ("bci", "Baoulé", Baoule, None, []),
    Basaa => ("bas", "Basaa", Basaa, None, ["Basa (Cameroon)"]),
    Bashkir => ("ba", "Bashkir", Bashkir, Some("bak_Cyrl"), ["bak", "巴什基尔语"]),
    Basque => ("eu", "Basque", Basque, Some("eus_Latn"), ["eus", "baq", "巴斯克语"]),
    BatakAngkola => ("akb", "Batak Angkola", BatakAngkola, None, []),
    BatakKaro => ("btx", "Batak Karo", BatakKaro, None, []),
    BatakSimalungun => ("bts", "Batak Simalungun", BatakSimalungun, None, []),
    BatakToba => ("bbc", "Batak Toba", BatakToba, None, []),
    Bavarian => ("bar", "Bavarian", Bavarian, None, []),
    Belarusian => ("be", "Belarusian", Belarusian, Some("bel_Cyrl"), ["bel", "白俄罗斯语"]),
    BelarusianTaraskievicaOrthography => ("be-tarask", "Belarusian (Taraskievica orthography)", Belarusian, None, []),
    BelizeKriolEnglish => ("bzj", "Belize Kriol English", BelizeKriolEnglish, None, []),
    Bemba => ("bem", "Bemba", Bemba, Some("bem_Latn"), ["Bemba (Zambia)"]),
    Bengali => ("bn", "Bengali", Bengali, Some("ben_Beng"), ["ben", "Bangla", "孟加拉语"]),
    Berber => ("ber", "Berber", Berber, None, []),
    Betawi => ("bew", "Betawi", Betawi, None, ["贝塔维语"]),
    Bhojpuri => ("bho", "Bhojpuri", Bhojpuri, Some("bho_Deva"), []),
    Bihari => ("bh", "Bihari", Bihari, None, ["bih"]),
    Bikol => ("bik", "Bikol", Bikol, None, []),
    Bimoba => ("bim", "Bimoba", Bimoba, None, []),
    Bislama => ("bi", "Bislama", Bislama, None, ["bis"]),
    Bodo => ("brx", "Bodo", Bodo, None, ["Bodo (India)"]),
    BokoBenin => ("bqc", "Boko (Benin)", BokoBenin, None, []),
    Bokobaru => ("bus", "Bokobaru", Bokobaru, None, []),
    Bosnian => ("bs", "Bosnian", Bosnian, Some("bos_Latn"), ["bos", "波斯尼亚语"]),
    BosnianCyrillic => ("bs-Cyrl", "Bosnian (Cyrillic)", Bosnian, None, []),
    BosnianLatin => ("bs-Latn", "Bosnian (Latin)", Bosnian, None, []),
    Braj => ("bra", "Braj", Braj, None, []),
    Breton => ("br", "Breton", Breton, None, ["bre"]),
    Buginese => ("bug", "Buginese", Buginese, Some("bug_Latn"), []),
    Bukiyip => ("ape", "Bukiyip", Bukiyip, None, []),
    Bulgarian => ("bg", "Bulgarian", Bulgarian, Some("bul_Cyrl"), ["bul", "保加利亚语"]),
    BulgarianBulgaria => ("bg-BG", "Bulgarian (Bulgaria)", Bulgarian, None, []),
    BuluCameroon => ("bum", "Bulu (Cameroon)", BuluCameroon, None, []),
    Bundeli => ("bns", "Bundeli", Bundeli, None, []),
    Buriat => ("bua", "Buriat", Buriat, None, []),
    Burmese => ("my", "Burmese", Burmese, Some("mya_Mymr"), ["mya", "bur", "缅甸语"]),
    CajamarcaQuechua => ("qvc", "Cajamarca Quechua", CajamarcaQuechua, None, []),
    CameroonPidgin => ("wes", "Cameroon Pidgin", CameroonPidgin, None, []),
    Cantonese => ("yue", "Cantonese", Cantonese, Some("yue_Hant"), ["Yue Chinese", "粤语"]),
    CaribbeanJavanese => ("jvn", "Caribbean Javanese", CaribbeanJavanese, None, []),
    CarpathianRomani => ("rmc", "Carpathian Romani", CarpathianRomani, None, []),
    Catalan => ("ca", "Catalan", Catalan, Some("cat_Latn"), ["cat", "加泰罗尼亚语"]),
    CatalanAndorra => ("ca-AD", "Catalan (Andorra)", Catalan, None, []),
    CatalanFrance => ("ca-FR", "Catalan (France)", Catalan, None, []),
    CatalanItaly => ("ca-IT", "Catalan (Italy)", Catalan, None, []),
    CatalanSpain => ("ca-ES", "Catalan (Spain)", Catalan, None, []),
    CanarHighlandQuichua => ("qxr", "Cañar Highland Quichua", CanarHighlandQuichua, None, []),
    Cebuano => ("ceb", "Cebuano", Cebuano, Some("ceb_Latn"), ["宿务语"]),
    CentralAtlasTamazight => ("tzm", "Central Atlas Tamazight", CentralAtlasTamazight, Some("tzm_Tfng"), []),
    CentralAymara => ("ayr", "Central Aymara", CentralAymara, Some("ayr_Latn"), []),
    CentralKanuri => ("knc", "Central Kanuri", CentralKanuri, None, []),
    CentralKanuriArabic => ("knc-Arab", "Central Kanuri (Arabic)", CentralKanuri, Some("knc_Arab"), []),
    CentralKanuriLatin => ("knc-Latn", "Central Kanuri (Latin)", CentralKanuri, Some("knc_Latn"), []),
    CentralKurdish => ("ckb", "Central Kurdish", CentralKurdish, Some("ckb_Arab"), ["Sorani", "Sorani Kurdish", "中库尔德语"]),
    CentralMazahua => ("maz", "Central Mazahua", CentralMazahua, None, []),
    CentralMelanau => ("mel", "Central Melanau", CentralMelanau, None, []),
    Chamorro => ("ch", "Chamorro", Chamorro, None, ["cha"]),
    Chavacano => ("cbk", "Chavacano", Chavacano, None, []),
    Chechen => ("ce", "Chechen", Chechen, None, ["che"]),
    Cherokee => ("chr", "Cherokee", Cherokee, None, []),
    Chhattisgarhi => ("hne", "Chhattisgarhi", Chhattisgarhi, Some("hne_Deva"), []),
    Chinese => ("zh", "Chinese", Chinese, None, ["zho", "chi", "Mandarin Chinese", "中文"]),
    ChineseChina => ("zh-CN", "Chinese (China)", Chinese, None, ["Chinese (Mainland China)"]),
    ChineseLatin => ("zh-Latn", "Chinese (Latin)", Chinese, None, []),
    ChineseSimplified => ("zh-Hans", "Chinese (Simplified)", Chinese, Some("zho_Hans"), ["Simplified Chinese"]),
    ChineseSimplifiedHongKong => ("zh-Hans-HK", "Chinese (Simplified, Hong Kong)", Chinese, None, []),
    ChineseSimplifiedMacao => ("zh-Hans-MO", "Chinese (Simplified, Macao)", Chinese, None, []),
    ChineseSimplifiedMalaysia => ("zh-Hans-MY", "Chinese (Simplified, Malaysia)", Chinese, None, []),
    ChineseSimplifiedSingapore => ("zh-Hans-SG", "Chinese (Simplified, Singapore)", Chinese, None, []),
    ChineseSwitzerland => ("zh-CH", "Chinese (Switzerland)", Chinese, None, []),
    ChineseTaiwan => ("zh-TW", "Chinese (Taiwan)", Chinese, None, []),
    ChineseTraditional => ("zh-Hant", "Chinese (Traditional)", Chinese, Some("zho_Hant"), ["zh-TR", "Traditional Chinese", "繁体中文"]),
    ChineseTraditionalHongKong => ("zh-Hant-HK", "Chinese (Traditional, Hong Kong)", Chinese, None, []),
    ChineseTraditionalMacao => ("zh-Hant-MO", "Chinese (Traditional, Macao)", Chinese, None, []),
    ChineseTraditionalMalaysia => ("zh-Hant-MY", "Chinese (Traditional, Malaysia)", Chinese, None, []),
    Chokwe => ("cjk", "Chokwe", Chokwe, Some("cjk_Latn"), []),
    Chol => ("ctu", "Chol", Chol, None, []),
    Chopi => ("cce", "Chopi", Chopi, None, []),
    Chuj => ("cac", "Chuj", Chuj, None, []),
    ChurchSlavic => ("cu", "Church Slavic", ChurchSlavic, None, ["chu"]),
    Chuukese => ("chk", "Chuukese", Chuukese, None, []),
    Chuvash => ("cv", "Chuvash", Chuvash, None, ["chv", "楚瓦什语"]),
    CongoSwahili => ("swc", "Congo Swahili", CongoSwahili, None, []),
    Cornish => ("kw", "Cornish", Cornish, None, ["cor"]),
    Corsican => ("co", "Corsican", Corsican, None, ["cos", "科西嘉语"]),
    Cree => ("cr", "Cree", Cree, None, ["cre"]),
    CrimeanTatar => ("crh", "Crimean Tatar", CrimeanTatar, None, []),
    CrimeanTatarLatin => ("crh-Latn", "Crimean Tatar (Latin)", CrimeanTatar, Some("crh_Latn"), []),
    Croatian => ("hr", "Croatian", Croatian, Some("hrv_Latn"), ["hrv", "克罗地亚语"]),
    CroatianBosniaHerzegovina => ("hr-BA", "Croatian (Bosnia & Herzegovina)", Croatian, None, []),
    CroatianCroatia => ("hr-HR", "Croatian (Croatia)", Croatian, None, []),
    Czech => ("cs", "Czech", Czech, Some("ces_Latn"), ["ces", "cze", "捷克语"]),
    CzechCzechia => ("cs-CZ", "Czech (Czechia)", Czech, None, []),
    Dadibi => ("mps", "Dadibi", Dadibi, None, []),
    Dagbani => ("dag", "Dagbani", Dagbani, None, []),
    Danish => ("da", "Danish", Danish, Some("dan_Latn"), ["dan", "丹麦语"]),
    DanishDenmark => ("da-DK", "Danish (Denmark)", Danish, None, []),
    DanishGreenland => ("da-GL", "Danish (Greenland)", Danish, None, []),
    Dari => ("prs", "Dari", Dari, Some("prs_Arab"), []),
    Dawro => ("dwr", "Dawro", Dawro, None, []),
    Dhundari => ("dhd", "Dhundari", Dhundari, None, []),
    Dinka => ("din", "Dinka", Dinka, None, []),
    Ditammari => ("tbz", "Ditammari", Ditammari, None, []),
    Divehi => ("dv", "Divehi", Divehi, None, ["div", "Dhivehi", "迪维希语"]),
    Dombe => ("dov", "Dombe", Dombe, None, []),
    Duala => ("dua", "Duala", Duala, None, []),
    Dutch => ("nl", "Dutch", Dutch, Some("nld_Latn"), ["nld", "dut", "荷兰语"]),
    DutchAruba => ("nl-AW", "Dutch (Aruba)", Dutch, None, []),
    DutchBelgium => ("nl-BE", "Dutch (Belgium)", Dutch, None, []),
    DutchCaribbeanNetherlands => ("nl-BQ", "Dutch (Caribbean Netherlands)", Dutch, None, []),
    DutchCuracao => ("nl-CW", "Dutch (Curaçao)", Dutch, None, []),
    DutchNetherlands => ("nl-NL", "Dutch (Netherlands)", Dutch, None, []),
    DutchSintMaarten => ("nl-SX", "Dutch (Sint Maarten)", Dutch, None, []),
    DutchSuriname => ("nl-SR", "Dutch (Suriname)", Dutch, None, []),
    Dyula => ("dyu", "Dyula", Dyula, Some("dyu_Latn"), []),
    Dzongkha => ("dz", "Dzongkha", Dzongkha, Some("dzo_Tibt"), ["dzo"]),
    EasternBalochi => ("bgp", "Eastern Balochi", EasternBalochi, None, []),
    EasternBolivianGuarani => ("gui", "Eastern Bolivian Guaraní", EasternBolivianGuarani, None, []),
    EasternBru => ("bru", "Eastern Bru", EasternBru, None, []),
    EasternHuastecaNahuatl => ("nhe", "Eastern Huasteca Nahuatl", EasternHuastecaNahuatl, None, []),
    EasternMaroonCreole => ("djk", "Eastern Maroon Creole", EasternMaroonCreole, None, []),
    EasternTamang => ("taj", "Eastern Tamang", EasternTamang, None, []),
    EasternYiddish => ("ydd", "Eastern Yiddish", EasternYiddish, Some("ydd_Hebr"), []),
    Edo => ("bin", "Edo", Edo, None, ["Bini"]),
    Efik => ("efi", "Efik", Efik, None, []),
    EgyptianArabic => ("arz", "Egyptian Arabic", EgyptianArabic, Some("arz_Arab"), ["埃及阿拉伯语"]),
    Enga => ("enq", "Enga", Enga, None, []),
    English => ("en", "English", English, Some("eng_Latn"), ["eng", "en-US", "英语"]),
    EnglishAmericanSamoa => ("en-AS", "English (American Samoa)", English, None, []),
    EnglishAnguilla => ("en-AI", "English (Anguilla)", English, None, []),
    EnglishAntiguaBarbuda => ("en-AG", "English (Antigua & Barbuda)", English, None, []),
    EnglishAustralia => ("en-AU", "English (Australia)", English, None, []),
    EnglishAustria => ("en-AT", "English (Austria)", English, None, []),
    EnglishBahamas => ("en-BS", "English (Bahamas)", English, None, []),
    EnglishBarbados => ("en-BB", "English (Barbados)", English, None, []),
    EnglishBelgium => ("en-BE", "English (Belgium)", English, None, []),
    EnglishBelize => ("en-BZ", "English (Belize)", English, None, []),
    EnglishBermuda => ("en-BM", "English (Bermuda)", English, None, []),
    EnglishBotswana => ("en-BW", "English (Botswana)", English, None, []),
    EnglishBritishIndianOceanTerritory => ("en-IO", "English (British Indian Ocean Territory)", English, None, []),
    EnglishBritishVirginIslands => ("en-VG", "English (British Virgin Islands)", English, None, []),
    EnglishBurundi => ("en-BI", "English (Burundi)", English, None, []),
    EnglishCameroon => ("en-CM", "English (Cameroon)", English, None, []),
    EnglishCanada => ("en-CA", "English (Canada)", English, None, []),
    EnglishCaymanIslands => ("en-KY", "English (Cayman Islands)", English, None, []),
    EnglishChristmasIsland => ("en-CX", "English (Christmas Island)", English, None, []),
    EnglishCocosKeelingIslands => ("en-CC", "English (Cocos [Keeling] Islands)", English, None, []),
    EnglishCookIslands => ("en-CK", "English (Cook Islands)", English, None, []),
    EnglishCyprus => ("en-CY", "English (Cyprus)", English, None, []),
    EnglishCzechia => ("en-CZ", "English (Czechia)", English, None, []),
    EnglishDenmark => ("en-DK", "English (Denmark)", English, None, []),
    EnglishDiegoGarcia => ("en-DG", "English (Diego Garcia)", English, None, []),
    EnglishDominica => ("en-DM", "English (Dominica)", English, None, []),
    EnglishEritrea => ("en-ER", "English (Eritrea)", English, None, []),
    EnglishEswatini => ("en-SZ", "English (Eswatini)", English, None, []),
    EnglishFalklandIslands => ("en-FK", "English (Falkland Islands)", English, None, []),
    EnglishFiji => ("en-FJ", "English (Fiji)", English, None, []),
    EnglishFinland => ("en-FI", "English (Finland)", English, None, []),
    EnglishFrance => ("en-FR", "English (France)", English, None, []),
    EnglishGambia => ("en-GM", "English (Gambia)", English, None, []),
    EnglishGermany => ("en-DE", "English (Germany)", English, None, []),
    EnglishGhana => ("en-GH", "English (Ghana)", English, None, []),
    EnglishGibraltar => ("en-GI", "English (Gibraltar)", English, None, []),
    EnglishGrenada => ("en-GD", "English (Grenada)", English, None, []),
    EnglishGuam => ("en-GU", "English (Guam)", English, None, []),
    EnglishGuernsey => ("en-GG", "English (Guernsey)", English, None, []),
    EnglishGuyana => ("en-GY", "English (Guyana)", English, None, []),
    EnglishHongKong => ("en-HK", "English (Hong Kong)", English, None, []),
    EnglishHungary => ("en-HU", "English (Hungary)", English, None, []),
    EnglishIndia => ("en-IN", "English (India)", English, None, []),
    EnglishIndonesia => ("en-ID", "English (Indonesia)", English, None, []),
    EnglishIreland => ("en-IE", "English (Ireland)", English, None, []),
    EnglishIsleOfMan => ("en-IM", "English (Isle of Man)", English, None, []),
    EnglishIsrael => ("en-IL", "English (Israel)", English, None, []),
    EnglishItaly => ("en-IT", "English (Italy)", English, None, []),
    EnglishJamaica => ("en-JM", "English (Jamaica)", English, None, []),
    EnglishJersey => ("en-JE", "English (Jersey)", English, None, []),
    EnglishKenya => ("en-KE", "English (Kenya)", English, None, []),
    EnglishKiribati => ("en-KI", "English (Kiribati)", English, None, []),
    EnglishLesotho => ("en-LS", "English (Lesotho)", English, None, []),
    EnglishLiberia => ("en-LR", "English (Liberia)", English, None, []),
    EnglishMacao => ("en-MO", "English (Macao)", English, None, []),
    EnglishMadagascar => ("en-MG", "English (Madagascar)", English, None, []),
    EnglishMalawi => ("en-MW", "English (Malawi)", English, None, []),
    EnglishMalaysia => ("en-MY", "English (Malaysia)", English, None, []),
    EnglishMaldives => ("en-MV", "English (Maldives)", English, None, []),
    EnglishMalta => ("en-MT", "English (Malta)", English, None, []),
    EnglishMarshallIslands => ("en-MH", "English (Marshall Islands)", English, None, []),
    EnglishMauritius => ("en-MU", "English (Mauritius)", English, None, []),
    EnglishMicronesia => ("en-FM", "English (Micronesia)", English, None, []),
    EnglishMontserrat => ("en-MS", "English (Montserrat)", English, None, []),
    EnglishNamibia => ("en-NA", "English (Namibia)", English, None, []),
    EnglishNauru => ("en-NR", "English (Nauru)", English, None, []),
    EnglishNetherlands => ("en-NL", "English (Netherlands)", English, None, []),
    EnglishNewZealand => ("en-NZ", "English (New Zealand)", English, None, []),
    EnglishNigeria => ("en-NG", "English (Nigeria)", English, None, []),
    EnglishNiue => ("en-NU", "English (Niue)", English, None, []),
    EnglishNorfolkIsland => ("en-NF", "English (Norfolk Island)", English, None, []),
    EnglishNorthernMarianaIslands => ("en-MP", "English (Northern Mariana Islands)", English, None, []),
    EnglishNorway => ("en-NO", "English (Norway)", English, None, []),
    EnglishPakistan => ("en-PK", "English (Pakistan)", English, None, []),
    EnglishPalau => ("en-PW", "English (Palau)", English, None, []),
    EnglishPapuaNewGuinea => ("en-PG", "English (Papua New Guinea)", English, None, []),
    EnglishPhilippines => ("en-PH", "English (Philippines)", English, None, []),
    EnglishPitcairnIslands => ("en-PN", "English (Pitcairn Islands)", English, None, []),
    EnglishPoland => ("en-PL", "English (Poland)", English, None, []),
    EnglishPortugal => ("en-PT", "English (Portugal)", English, None, []),
    EnglishPuertoRico => ("en-PR", "English (Puerto Rico)", English, None, []),
    EnglishRomania => ("en-RO", "English (Romania)", English, None, []),
    EnglishRwanda => ("en-RW", "English (Rwanda)", English, None, []),
    EnglishSamoa => ("en-WS", "English (Samoa)", English, None, []),
    EnglishSeychelles => ("en-SC", "English (Seychelles)", English, None, []),
    EnglishSierraLeone => ("en-SL", "English (Sierra Leone)", English, None, []),
    EnglishSingapore => ("en-SG", "English (Singapore)", English, None, []),
    EnglishSintMaarten => ("en-SX", "English (Sint Maarten)", English, None, []),
    EnglishSlovakia => ("en-SK", "English (Slovakia)", English, None, []),
    EnglishSlovenia => ("en-SI", "English (Slovenia)", English, None, []),
    EnglishSolomonIslands => ("en-SB", "English (Solomon Islands)", English, None, []),
    EnglishSouthAfrica => ("en-ZA", "English (South Africa)", English, None, []),
    EnglishSouthGeorgiaSouthSandwichIslands => ("en-GS", "English (South Georgia & South Sandwich Islands)", English, None, []),
    EnglishSouthSudan => ("en-SS", "English (South Sudan)", English, None, []),
    EnglishSpain => ("en-ES", "English (Spain)", English, None, []),
    EnglishStHelena => ("en-SH", "English (St. Helena)", English, None, []),
    EnglishStKittsNevis => ("en-KN", "English (St. Kitts & Nevis)", English, None, []),
    EnglishStLucia => ("en-LC", "English (St. Lucia)", English, None, []),
    EnglishStVincentGrenadines => ("en-VC", "English (St. Vincent & Grenadines)", English, None, []),
    EnglishSudan => ("en-SD", "English (Sudan)", English, None, []),
    EnglishSweden => ("en-SE", "English (Sweden)", English, None, []),
    EnglishSwitzerland => ("en-CH", "English (Switzerland)", English, None, []),
    EnglishTanzania => ("en-TZ", "English (Tanzania)", English, None, []),
    EnglishTokelau => ("en-TK", "English (Tokelau)", English, None, []),
    EnglishTonga => ("en-TO", "English (Tonga)", English, None, []),
    EnglishTrinidadTobago => ("en-TT", "English (Trinidad & Tobago)", English, None, []),
    EnglishTurksCaicosIslands => ("en-TC", "English (Turks & Caicos Islands)", English, None, []),
    EnglishTuvalu => ("en-TV", "English (Tuvalu)", English, None, []),
    EnglishUSOutlyingIslands => ("en-UM", "English (U.S. Outlying Islands)", English, None, []),
    EnglishUSVirginIslands => ("en-VI", "English (U.S. Virgin Islands)", English, None, []),
    EnglishUganda => ("en-UG", "English (Uganda)", English, None, []),
    EnglishUnitedArabEmirates => ("en-AE", "English (United Arab Emirates)", English, None, []),
    EnglishUnitedKingdom => ("en-GB", "English (United Kingdom)", English, None, []),
    EnglishVanuatu => ("en-VU", "English (Vanuatu)", English, None, []),
    EnglishZambia => ("en-ZM", "English (Zambia)", English, None, []),
    EnglishZimbabwe => ("en-ZW", "English (Zimbabwe)", English, None, []),
    Epena => ("sja", "Epena", Epena, None, []),
    Erzya => ("myv", "Erzya", Erzya, None, []),
    Esan => ("ish", "Esan", Esan, None, []),
    Esperanto => ("eo", "Esperanto", Esperanto, Some("epo_Latn"), ["epo", "世界语"]),
    Estonian => ("et", "Estonian", Estonian, Some("est_Latn"), ["est", "爱沙尼亚语"]),
    EstonianEstonia => ("et-EE", "Estonian (Estonia)", Estonian, None, []),
    Ewe => ("ee", "Ewe", Ewe, Some("ewe_Latn"), []),
    EweTogo => ("ee-TG", "Ewe (Togo)", Ewe, None, []),
    FalamChin => ("cfm", "Falam Chin", FalamChin, None, []),
    Faroese => ("fo", "Faroese", Faroese, Some("fao_Latn"), ["fao", "法罗语"]),
    FaroeseDenmark => ("fo-DK", "Faroese (Denmark)", Faroese, None, []),
    FijiHindi => ("hif", "Fiji Hindi", FijiHindi, None, ["斐济印地语"]),
    Fijian => ("fj", "Fijian", Fijian, Some("fij_Latn"), ["fij"]),
    Filipino => ("fil", "Filipino", Filipino, None, ["Pilipino", "菲律宾语"]),
    FilipinoPhilippines => ("fil-PH", "Filipino (Philippines)", Filipino, None, []),
    Finnish => ("fi", "Finnish", Finnish, Some("fin_Latn"), ["fin", "芬兰语"]),
    FinnishFinland => ("fi-FI", "Finnish (Finland)", Finnish, None, []),
    Fipa => ("fip", "Fipa", Fipa, None, []),
    Fon => ("fon", "Fon", Fon, Some("fon_Latn"), []),
    French => ("fr", "French", French, Some("fra_Latn"), ["fra", "fre", "法语"]),
    FrenchAlgeria => ("fr-DZ", "French (Algeria)", French, None, []),
    FrenchBelgium => ("fr-BE", "French (Belgium)", French, None, []),
    FrenchBenin => ("fr-BJ", "French (Benin)", French, None, []),
    FrenchBurkinaFaso => ("fr-BF", "French (Burkina Faso)", French, None, []),
    FrenchBurundi => ("fr-BI", "French (Burundi)", French, None, []),
    FrenchCameroon => ("fr-CM", "French (Cameroon)", French, None, []),
    FrenchCanada => ("fr-CA", "French (Canada)", French, None, []),
    FrenchCentralAfricanRepublic => ("fr-CF", "French (Central African Republic)", French, None, []),
    FrenchChad => ("fr-TD", "French (Chad)", French, None, []),
    FrenchComoros => ("fr-KM", "French (Comoros)", French, None, []),
    FrenchCongoBrazzaville => ("fr-CG", "French (Congo - Brazzaville)", French, None, []),
    FrenchCongoKinshasa => ("fr-CD", "French (Congo - Kinshasa)", French, None, []),
    FrenchCoteDIvoire => ("fr-CI", "French (Côte d’Ivoire)", French, None, []),
    FrenchDjibouti => ("fr-DJ", "French (Djibouti)", French, None, []),
    FrenchEquatorialGuinea => ("fr-GQ", "French (Equatorial Guinea)", French, None, []),
    FrenchFrance => ("fr-FR", "French (France)", French, None, []),
    FrenchFrenchGuiana => ("fr-GF", "French (French Guiana)", French, None, []),
    FrenchFrenchPolynesia => ("fr-PF", "French (French Polynesia)", French, None, []),
    FrenchGabon => ("fr-GA", "French (Gabon)", French, None, []),
    FrenchGuadeloupe => ("fr-GP", "French (Guadeloupe)", French, None, []),
    FrenchGuinea => ("fr-GN", "French (Guinea)", French, None, []),
    FrenchHaiti => ("fr-HT", "French (Haiti)", French, None, []),
    FrenchLuxembourg => ("fr-LU", "French (Luxembourg)", French, None, []),
    FrenchMadagascar => ("fr-MG", "French (Madagascar)", French, None, []),
    FrenchMali => ("fr-ML", "French (Mali)", French, None, []),
    FrenchMartinique => ("fr-MQ", "French (Martinique)", French, None, []),
    FrenchMauritania => ("fr-MR", "French (Mauritania)", French, None, []),
    FrenchMauritius => ("fr-MU", "French (Mauritius)", French, None, []),
    FrenchMayotte => ("fr-YT", "French (Mayotte)", French, None, []),
    FrenchMonaco => ("fr-MC", "French (Monaco)", French, None, []),
    FrenchMorocco => ("fr-MA", "French (Morocco)", French, None, []),
    FrenchNewCaledonia => ("fr-NC", "French (New Caledonia)", French, None, []),
    FrenchNiger => ("fr-NE", "French (Niger)", French, None, []),
    FrenchRwanda => ("fr-RW", "French (Rwanda)", French, None, []),
    FrenchReunion => ("fr-RE", "French (Réunion)", French, None, []),
    FrenchSenegal => ("fr-SN", "French (Senegal)", French, None, []),
    FrenchSeychelles => ("fr-SC", "French (Seychelles)", French, None, []),
    FrenchStBarthelemy => ("fr-BL", "French (St. Barthélemy)", French, None, []),
    FrenchStMartin => ("fr-MF", "French (St. Martin)", French, None, []),
    FrenchStPierreMiquelon => ("fr-PM", "French (St. Pierre & Miquelon)", French, None, []),
    FrenchSwitzerland => ("fr-CH", "French (Switzerland)", French, None, []),
    FrenchSyria => ("fr-SY", "French (Syria)", French, None, []),
    FrenchTogo => ("fr-TG", "French (Togo)", French, None, []),
    FrenchTunisia => ("fr-TN", "French (Tunisia)", French, None, []),
    FrenchVanuatu => ("fr-VU", "French (Vanuatu)", French, None, []),
    FrenchWallisFutuna => ("fr-WF", "French (Wallis & Futuna)", French, None, []),
    Friulian => ("fur", "Friulian", Friulian, Some("fur_Latn"), []),
    Fula => ("ff", "Fula", Fula, None, ["ful"]),
    FulaAdlam => ("ff-Adlm", "Fula (Adlam)", Fula, None, []),
    FulaAdlamBurkinaFaso => ("ff-Adlm-BF", "Fula (Adlam, Burkina Faso)", Fula, None, []),
    FulaAdlamCameroon => ("ff-Adlm-CM", "Fula (Adlam, Cameroon)", Fula, None, []),
    FulaAdlamGambia => ("ff-Adlm-GM", "Fula (Adlam, Gambia)", Fula, None, []),
    FulaAdlamGhana => ("ff-Adlm-GH", "Fula (Adlam, Ghana)", Fula, None, []),
    FulaAdlamGuineaBissau => ("ff-Adlm-GW", "Fula (Adlam, Guinea-Bissau)", Fula, None, []),
    FulaAdlamLiberia => ("ff-Adlm-LR", "Fula (Adlam, Liberia)", Fula, None, []),
    FulaAdlamMauritania => ("ff-Adlm-MR", "Fula (Adlam, Mauritania)", Fula, None, []),
    FulaAdlamNiger => ("ff-Adlm-NE", "Fula (Adlam, Niger)", Fula, None, []),
    FulaAdlamNigeria => ("ff-Adlm-NG", "Fula (Adlam, Nigeria)", Fula, None, []),
    FulaAdlamSenegal => ("ff-Adlm-SN", "Fula (Adlam, Senegal)", Fula, None, []),
    FulaAdlamSierraLeone => ("ff-Adlm-SL", "Fula (Adlam, Sierra Leone)", Fula, None, []),
    FulaLatin => ("ff-Latn", "Fula (Latin)", Fula, None, []),
    FulaLatinBurkinaFaso => ("ff-Latn-BF", "Fula (Latin, Burkina Faso)", Fula, None, []),
    FulaLatinCameroon => ("ff-Latn-CM", "Fula (Latin, Cameroon)", Fula, None, []),
    FulaLatinGambia => ("ff-Latn-GM", "Fula (Latin, Gambia)", Fula, None, []),
    FulaLatinGhana => ("ff-Latn-GH", "Fula (Latin, Ghana)", Fula, None, []),
    FulaLatinGuinea => ("ff-Latn-GN", "Fula (Latin, Guinea)", Fula, None, []),
    FulaLatinGuineaBissau => ("ff-Latn-GW", "Fula (Latin, Guinea-Bissau)", Fula, None, []),
    FulaLatinLiberia => ("ff-Latn-LR", "Fula (Latin, Liberia)", Fula, None, []),
    FulaLatinMauritania => ("ff-Latn-MR", "Fula (Latin, Mauritania)", Fula, None, []),
    FulaLatinNiger => ("ff-Latn-NE", "Fula (Latin, Niger)", Fula, None, []),
    FulaLatinNigeria => ("ff-Latn-NG", "Fula (Latin, Nigeria)", Fula, None, []),
    FulaLatinSierraLeone => ("ff-Latn-SL", "Fula (Latin, Sierra Leone)", Fula, None, []),
    Gagauz => ("gag", "Gagauz", Gagauz, None, []),
    Galician => ("gl", "Galician", Galician, Some("glg_Latn"), ["glg", "加利西亚语"]),
    Ganda => ("lg", "Ganda", Ganda, Some("lug_Latn"), ["lug", "Luganda"]),
    Garhwali => ("gbm", "Garhwali", Garhwali, None, []),
    Garifuna => ("cab", "Garifuna", Garifuna, None, []),
    Georgian => ("ka", "Georgian", Georgian, Some("kat_Geor"), ["kat", "geo", "格鲁吉亚语"]),
    German => ("de", "German", German, Some("deu_Latn"), ["deu", "ger", "德语"]),
    GermanAustria => ("de-AT", "German (Austria)", German, None, []),
    GermanBelgium => ("de-BE", "German (Belgium)", German, None, []),
    GermanGermany => ("de-DE", "German (Germany)", German, None, []),
    GermanItaly => ("de-IT", "German (Italy)", German, None, []),
    GermanLiechtenstein => ("de-LI", "German (Liechtenstein)", German, None, []),
    GermanLuxembourg => ("de-LU", "German (Luxembourg)", German, None, []),
    GermanSwitzerland => ("de-CH", "German (Switzerland)", German, None, []),
    Ghomala => ("bbj", "Ghomala", Ghomala, None, ["Ghomálá'"]),
    Gilbertese => ("gil", "Gilbertese", Gilbertese, None, []),
    GoanKonkani => ("gom", "Goan Konkani", GoanKonkani, None, []),
    Gofa => ("gof", "Gofa", Gofa, None, []),
    Gorontalo => ("gor", "Gorontalo", Gorontalo, None, []),
    Greek => ("el", "Greek", Greek, Some("ell_Grek"), ["ell", "gre", "Modern Greek", "希腊语"]),
    GreekCyprus => ("el-CY", "Greek (Cyprus)", Greek, None, []),
    GreekGreece => ("el-GR", "Greek (Greece)", Greek, None, []),
    GreekPolytonic => ("el-polyton", "Greek (Polytonic)", Greek, None, []),
    Guahibo => ("guh", "Guahibo", Guahibo, None, []),
    Guajajara => ("gub", "Guajajára", Guajajara, None, []),
    Guarani => ("gn", "Guarani", Guarani, Some("grn_Latn"), ["grn"]),
    GuerreroAmuzgo => ("amu", "Guerrero Amuzgo", GuerreroAmuzgo, None, []),
    GuerreroNahuatl => ("ngu", "Guerrero Nahuatl", GuerreroNahuatl, None, []),
    Gujarati => ("gu", "Gujarati", Gujarati, Some("guj_Gujr"), ["guj", "古吉拉特语"]),
    GujaratiIndia => ("gu-IN", "Gujarati (India)", Gujarati, None, []),
    Gulay => ("gvl", "Gulay", Gulay, None, []),
    GulfArabic => ("afb", "Gulf Arabic", GulfArabic, None, []),
    GuyaneseCreoleEnglish => ("gyn", "Guyanese Creole English", GuyaneseCreoleEnglish, None, []),
    HaitianCreole => ("ht", "Haitian Creole", HaitianCreole, Some("hat_Latn"), ["hat", "Haitian", "海地克里奥尔语"]),
    HakhaChin => ("cnh", "Hakha Chin", HakhaChin, None, ["哈卡钦语"]),
    Haryanvi => ("bgc", "Haryanvi", Haryanvi, None, []),
    Hassaniyya => ("mey", "Hassaniyya", Hassaniyya, None, []),
    Hausa => ("ha", "Hausa", Hausa, Some("hau_Latn"), ["hau", "豪萨语"]),
    HausaArabic => ("ha-Arab", "Hausa (Arabic)", Hausa, None, []),
    HausaArabicSudan => ("ha-Arab-SD", "Hausa (Arabic, Sudan)", Hausa, None, []),
    HausaGhana => ("ha-GH", "Hausa (Ghana)", Hausa, None, []),
    HausaNiger => ("ha-NE", "Hausa (Niger)", Hausa, None, []),
    Hawaiian => ("haw", "Hawaiian", Hawaiian, None, ["夏威夷语"]),
    Hebrew => ("he", "Hebrew", Hebrew, Some("heb_Hebr"), ["heb", "iw", "Modern Hebrew", "希伯来语"]),
    HebrewIsrael => ("he-IL", "Hebrew (Israel)", Hebrew, None, []),
    Herero => ("hz", "Herero", Herero, None, ["her"]),
    Hiligaynon => ("hil", "Hiligaynon", Hiligaynon, None, ["希利盖农语"]),
    Hindi => ("hi", "Hindi", Hindi, Some("hin_Deva"), ["hin", "印地语"]),
    HindiIndia => ("hi-IN", "Hindi (India)", Hindi, None, []),
    HindiLatin => ("hi-Latn", "Hindi (Latin)", Hindi, None, ["印地语（拉丁字母）"]),
    HiriMotu => ("ho", "Hiri Motu", HiriMotu, None, ["hmo"]),
    Hmong => ("hmn", "Hmong", Hmong, None, []),
    HuallagaHuanucoQuechua => ("qub", "Huallaga Huánuco Quechua", HuallagaHuanucoQuechua, None, []),
    Huastec => ("hus", "Huastec", Huastec, None, []),
    Huli => ("hui", "Huli", Huli, None, []),
    Hungarian => ("hu", "Hungarian", Hungarian, Some("hun_Latn"), ["hun", "匈牙利语"]),
    HungarianHungary => ("hu-HU", "Hungarian (Hungary)", Hungarian, None, []),
    Iban => ("iba", "Iban", Iban, None, []),
    Ibibio => ("ibb", "Ibibio", Ibibio, None, []),
    Icelandic => ("is", "Icelandic", Icelandic, Some("isl_Latn"), ["isl", "ice", "冰岛语"]),
    Ido => ("io", "Ido", Ido, None, []),
    Igbo => ("ig", "Igbo", Igbo, Some("ibo_Latn"), ["ibo", "伊博语"]),
    Iloko => ("ilo", "Iloko", Iloko, Some("ilo_Latn"), ["Ilocano"]),
    ImbaburaHighlandQuichua => ("qvi", "Imbabura Highland Quichua", ImbaburaHighlandQuichua, None, []),
    Indonesian => ("id", "Indonesian", Indonesian, Some("ind_Latn"), ["ind", "in", "印尼语"]),
    IndonesianIndonesia => ("id-ID", "Indonesian (Indonesia)", Indonesian, None, []),
    Inga => ("inb", "Inga", Inga, None, []),
    Interlingua => ("ia", "Interlingua", Interlingua, None, ["ina"]),
    Interlingue => ("ie", "Interlingue", Interlingue, None, ["ile"]),
    Inuktitut => ("iu", "Inuktitut", Inuktitut, None, ["iku"]),
    InuktitutLatin => ("iu-Latn", "Inuktitut (Latin)", Inuktitut, None, []),
    Inupiaq => ("ik", "Inupiaq", Inupiaq, None, ["ipk"]),
    Irish => ("ga", "Irish", Irish, Some("gle_Latn"), ["gle", "爱尔兰语"]),
    IrishUnitedKingdom => ("ga-GB", "Irish (United Kingdom)", Irish, None, []),
    Isoko => ("iso", "Isoko", Isoko, None, []),
    Italian => ("it", "Italian", Italian, Some("ita_Latn"), ["ita", "意大利语"]),
    ItalianItaly => ("it-IT", "Italian (Italy)", Italian, None, []),
    ItalianSanMarino => ("it-SM", "Italian (San Marino)", Italian, None, []),
    ItalianSwitzerland => ("it-CH", "Italian (Switzerland)", Italian, None, []),
    ItalianVaticanCity => ("it-VA", "Italian (Vatican City)", Italian, None, []),
    IuMien => ("ium", "Iu Mien", IuMien, None, []),
    Izii => ("izz", "Izii", Izii, None, []),
    JamaicanCreoleEnglish => ("jam", "Jamaican Creole English", JamaicanCreoleEnglish, None, []),
    JambiMalay => ("jax", "Jambi Malay", JambiMalay, None, []),
    Japanese => ("ja", "Japanese", Japanese, Some("jpn_Jpan"), ["jpn", "日语"]),
    JapaneseJapan => ("ja-JP", "Japanese (Japan)", Japanese, None, []),
    Javanese => ("jv", "Javanese", Javanese, Some("jav_Latn"), ["jav", "爪哇语"]),
    Kiche => ("quc", "K'iche'", Kiche, None, []),
    Kabardian => ("kbd", "Kabardian", Kabardian, None, []),
    Kabiye => ("kbp", "Kabiyè", Kabiye, Some("kbp_Latn"), ["Kabiyé", "Kabiye"]),
    Kabuverdianu => ("kea", "Kabuverdianu", Kabuverdianu, Some("kea_Latn"), []),
    Kabyle => ("kab", "Kabyle", Kabyle, Some("kab_Latn"), []),
    Kachin => ("kac", "Kachin", Kachin, Some("kac_Latn"), []),
    KadazanDusun => ("dtp", "Kadazan Dusun", KadazanDusun, None, []),
    Kalaallisut => ("kl", "Kalaallisut", Kalaallisut, None, ["kal", "Greenlandic", "格陵兰语"]),
    Kalmyk => ("xal", "Kalmyk", Kalmyk, None, []),
    Kamba => ("kam", "Kamba", Kamba, Some("kam_Latn"), ["Kamba (Kenya)"]),
    Kanauji => ("bjj", "Kanauji", Kanauji, None, []),
    Kannada => ("kn", "Kannada", Kannada, Some("kan_Knda"), ["kan", "卡纳达语"]),
    KannadaIndia => ("kn-IN", "Kannada (India)", Kannada, None, []),
    Kanuri => ("kr", "Kanuri", Kanuri, None, ["kau"]),
    KanuriArabic => ("kr-Arab", "Kanuri (Arabic)", Kanuri, None, []),
    Kaonde => ("kqn", "Kaonde", Kaonde, None, []),
    Kaqchikel => ("cak", "Kaqchikel", Kaqchikel, None, []),
    KarachayBalkar => ("krc", "Karachay-Balkar", KarachayBalkar, None, []),
    Karakalpak => ("kaa", "Karakalpak", Karakalpak, None, ["Kara-Kalpak"]),
    KarakalpakLatin => ("kaa-Latn", "Karakalpak (Latin)", Karakalpak, None, []),
    Kashmiri => ("ks", "Kashmiri", Kashmiri, None, ["kas"]),
    KashmiriArabic => ("ks-Arab", "Kashmiri (Arabic)", Kashmiri, Some("kas_Arab"), []),
    KashmiriDevanagari => ("ks-Deva", "Kashmiri (Devanagari)", Kashmiri, Some("kas_Deva"), []),
    Kazakh => ("kk", "Kazakh", Kazakh, None, ["kaz", "哈萨克语"]),
    KazakhArabic => ("kk-Arab", "Kazakh (Arabic)", Kazakh, None, ["Arabic Kazakh", "阿拉伯字母哈萨克语"]),
    KazakhCyrillic => ("kk-Cyrl", "Kazakh (Cyrillic)", Kazakh, Some("kaz_Cyrl"), ["Cyrillic Kazakh", "西里尔哈萨克语"]),
    KazakhKazakhstan => ("kk-KZ", "Kazakh (Kazakhstan)", Kazakh, None, []),
    KedahMalay => ("meo", "Kedah Malay", KedahMalay, None, []),
    Kekchi => ("kek", "Kekchí", Kekchi, None, []),
    KeleyIKallahan => ("ify", "Keley-I Kallahan", KeleyIKallahan, None, []),
    Khakas => ("kjh", "Khakas", Khakas, None, []),
    KhalkhaMongolian => ("khk", "Khalkha Mongolian", KhalkhaMongolian, Some("khk_Cyrl"), ["Halh Mongolian"]),
    Khasi => ("kha", "Khasi", Khasi, None, []),
    Khmer => ("km", "Khmer", Khmer, Some("khm_Khmr"), ["khm", "Central Khmer", "高棉语"]),
    Khmu => ("kjg", "Khmu", Khmu, None, []),
    Kikuyu => ("ki", "Kikuyu", Kikuyu, Some("kik_Latn"), ["kik"]),
    Kimbundu => ("kmb", "Kimbundu", Kimbundu, Some("kmb_Latn"), []),
    KinarayA => ("krj", "Kinaray-a", KinarayA, None, []),
    Kinyarwanda => ("rw", "Kinyarwanda", Kinyarwanda, Some("kin_Latn"), ["kin", "卢旺达语"]),
    KitubaDemocraticRepublicOfCongo => ("ktu", "Kituba (Democratic Republic of Congo)", KitubaDemocraticRepublicOfCongo, None, []),
    Klingon => ("tlh", "Klingon", Klingon, None, []),
    KokBorok => ("trp", "Kok Borok", KokBorok, None, []),
    Komi => ("kv", "Komi", Komi, None, ["kom"]),
    KomiPermyak => ("koi", "Komi-Permyak", KomiPermyak, None, []),
    Kongo => ("kg", "Kongo", Kongo, Some("kon_Latn"), ["kon", "Kikongo"]),
    Konkani => ("kok", "Konkani", Konkani, None, []),
    Korean => ("ko", "Korean", Korean, Some("kor_Hang"), ["kor", "韩语"]),
    KoreanChina => ("ko-CN", "Korean (China)", Korean, None, []),
    KoreanNorthKorea => ("ko-KP", "Korean (North Korea)", Korean, None, []),
    KoreanSouthKorea => ("ko-KR", "Korean (South Korea)", Korean, None, []),
    Kosraean => ("kos", "Kosraean", Kosraean, None, []),
    Krio => ("kri", "Krio", Krio, None, []),
    Kuanua => ("ksd", "Kuanua", Kuanua, None, []),
    Kuanyama => ("kj", "Kuanyama", Kuanyama, None, ["kua"]),
    Kumaoni => ("kfy", "Kumaoni", Kumaoni, None, []),
    Kumyk => ("kum", "Kumyk", Kumyk, None, []),
    KupangMalay => ("mkn", "Kupang Malay", KupangMalay, None, []),
    Kurdish => ("ku", "Kurdish", Kurdish, None, ["kur", "库尔德语"]),
    Kyrgyz => ("ky", "Kyrgyz", Kyrgyz, Some("kir_Cyrl"), ["kir", "Kirghiz", "吉尔吉斯语"]),
    Lahu => ("lhu", "Lahu", Lahu, None, []),
    LambayequeQuechua => ("quf", "Lambayeque Quechua", LambayequeQuechua, None, []),
    LangoUganda => ("laj", "Lango (Uganda)", LangoUganda, None, []),
    Lao => ("lo", "Lao", Lao, Some("lao_Laoo"), ["老挝语"]),
    Latgalian => ("ltg", "Latgalian", Latgalian, Some("ltg_Latn"), []),
    Latin => ("la", "Latin", Latin, None, ["lat", "拉丁语"]),
    Latvian => ("lv", "Latvian", Latvian, Some("lvs_Latn"), ["lav", "lvs", "拉脱维亚语"]),
    LatvianLatvia => ("lv-LV", "Latvian (Latvia)", Latvian, None, []),
    LevantineArabic => ("apc", "Levantine Arabic", LevantineArabic, Some("apc_Arab"), ["黎凡特阿拉伯语"]),
    LibyanArabic => ("ayl", "Libyan Arabic", LibyanArabic, None, []),
    Ligurian => ("lij", "Ligurian", Ligurian, Some("lij_Latn"), []),
    Limburgish => ("li", "Limburgish", Limburgish, Some("lim_Latn"), ["lim"]),
    Lingala => ("ln", "Lingala", Lingala, Some("lin_Latn"), ["lin"]),
    LingalaAngola => ("ln-AO", "Lingala (Angola)", Lingala, None, []),
    LingalaCentralAfricanRepublic => ("ln-CF", "Lingala (Central African Republic)", Lingala, None, []),
    LingalaCongoBrazzaville => ("ln-CG", "Lingala (Congo - Brazzaville)", Lingala, None, []),
    Lithuanian => ("lt", "Lithuanian", Lithuanian, Some("lit_Latn"), ["lit", "立陶宛语"]),
    LithuanianLithuania => ("lt-LT", "Lithuanian (Lithuania)", Lithuanian, None, []),
    Lombard => ("lmo", "Lombard", Lombard, Some("lmo_Latn"), []),
    LowGerman => ("nds", "Low German", LowGerman, None, ["低地德语"]),
    LowGermanNetherlands => ("nds-NL", "Low German (Netherlands)", LowGerman, None, []),
    Lozi => ("loz", "Lozi", Lozi, None, []),
    LubaKasai => ("lua", "Luba-Kasai", LubaKasai, Some("lua_Latn"), ["Luba-Lulua"]),
    LubaKatanga => ("lu", "Luba-Katanga", LubaKatanga, None, ["lub"]),
    Lunda => ("lun", "Lunda", Lunda, None, []),
    Luo => ("luo", "Luo", Luo, Some("luo_Latn"), ["Luo (Kenya and Tanzania)"]),
    Luxembourgish => ("lb", "Luxembourgish", Luxembourgish, Some("ltz_Latn"), ["ltz", "卢森堡语"]),
    MaasinaFulfulde => ("ffm", "Maasina Fulfulde", MaasinaFulfulde, None, []),
    Macedonian => ("mk", "Macedonian", Macedonian, Some("mkd_Cyrl"), ["mkd", "mac", "马其顿语"]),
    Madurese => ("mad", "Madurese", Madurese, None, []),
    Magahi => ("mag", "Magahi", Magahi, Some("mag_Deva"), []),
    Maithili => ("mai", "Maithili", Maithili, Some("mai_Deva"), []),
    Makasar => ("mak", "Makasar", Makasar, None, []),
    Makhuwa => ("vmw", "Makhuwa", Makhuwa, None, []),
    MakhuwaMeetto => ("mgh", "Makhuwa-Meetto", MakhuwaMeetto, None, []),
    Malagasy => ("mg", "Malagasy", Malagasy, None, ["mlg", "马达加斯加语"]),
    Malay => ("ms", "Malay", Malay, Some("zsm_Latn"), ["msa", "may", "zsm", "马来语"]),
    MalayArabic => ("ms-Arab", "Malay (Arabic)", Malay, None, []),
    MalayArabicBrunei => ("ms-Arab-BN", "Malay (Arabic, Brunei)", Malay, None, []),
    MalayBrunei => ("ms-BN", "Malay (Brunei)", Malay, None, []),
    MalayIndonesia => ("ms-ID", "Malay (Indonesia)", Malay, None, []),
    MalaySingapore => ("ms-SG", "Malay (Singapore)", Malay, None, []),
    Malayalam => ("ml", "Malayalam", Malayalam, Some("mal_Mlym"), ["mal", "马拉雅拉姆语"]),
    MalayalamIndia => ("ml-IN", "Malayalam (India)", Malayalam, None, []),
    Maltese => ("mt", "Maltese", Maltese, Some("mlt_Latn"), ["mlt", "马耳他语"]),
    Malvi => ("mup", "Malvi", Malvi, None, []),
    Mam => ("mam", "Mam", Mam, None, []),
    ManadoMalay => ("xmm", "Manado Malay", ManadoMalay, None, []),
    Manggarai => ("mqy", "Manggarai", Manggarai, None, []),
    Manipuri => ("mni", "Manipuri", Manipuri, Some("mni_Beng"), ["Meitei"]),
    Manx => ("gv", "Manx", Manx, None, ["glv"]),
    Mapudungun => ("arn", "Mapudungun", Mapudungun, None, []),
    Maranao => ("mrw", "Maranao", Maranao, None, []),
    Marathi => ("mr", "Marathi", Marathi, Some("mar_Deva"), ["mar", "马拉地语"]),
    MarathiIndia => ("mr-IN", "Marathi (India)", Marathi, None, []),
    Mari => ("chm", "Mari", Mari, None, ["Mari (Russia)"]),
    Marshallese => ("mh", "Marshallese", Marshallese, None, ["mah"]),
    Marwari => ("mwr", "Marwari", Marwari, None, []),
    Masai => ("mas", "Masai", Masai, None, []),
    Masbatenyo => ("msb", "Masbatenyo", Masbatenyo, None, []),
    MatigsalugManobo => ("mbt", "Matigsalug Manobo", MatigsalugManobo, None, []),
    MauritianCreole => ("mfe", "Mauritian Creole", MauritianCreole, None, ["Morisyen"]),
    MeadowMari => ("mhr", "Meadow Mari", MeadowMari, None, ["Eastern Mari"]),
    MesopotamianArabic => ("acm", "Mesopotamian Arabic", MesopotamianArabic, Some("acm_Arab"), []),
    Mewari => ("mtr", "Mewari", Mewari, None, []),
    Minangkabau => ("min", "Minangkabau", Minangkabau, Some("min_Latn"), []),
    Mirandese => ("mwl", "Mirandese", Mirandese, None, []),
    Mizo => ("lus", "Mizo", Mizo, Some("lus_Latn"), ["Lushai", "米佐语"]),
    Moksha => ("mdf", "Moksha", Moksha, None, []),
    MonLanguage => ("mnw", "Mon language", MonLanguage, None, []),
    Mongolian => ("mn", "Mongolian", Mongolian, None, ["mon", "蒙古语"]),
    MongolianCyrillic => ("mn-Cyrl", "Mongolian (Cyrillic)", Mongolian, None, ["Cyrillic Mongolian", "西里尔蒙古语"]),
    MoroccanArabic => ("ary", "Moroccan Arabic", MoroccanArabic, Some("ary_Arab"), ["摩洛哥阿拉伯语"]),
    Mossi => ("mos", "Mossi", Mossi, Some("mos_Latn"), []),
    Motu => ("meu", "Motu", Motu, None, []),
    Mutu => ("tuc", "Mutu", Mutu, None, []),
    Miskito => ("miq", "Mískito", Miskito, None, []),
    Maori => ("mi", "Māori", Maori, Some("mri_Latn"), ["mri", "mao", "Maori", "毛利语"]),
    Naga => ("nag", "Naga", Naga, None, []),
    NajdiArabic => ("ars", "Najdi Arabic", NajdiArabic, Some("ars_Arab"), ["内志阿拉伯语"]),
    Nande => ("nnb", "Nande", Nande, None, []),
    Nandi => ("niq", "Nandi", Nandi, None, []),
    Nauru => ("na", "Nauru", Nauru, None, ["nau"]),
    Navajo => ("nv", "Navajo", Navajo, None, ["nav"]),
    Ndau => ("ndc", "Ndau", Ndau, None, []),
    Ndonga => ("ng", "Ndonga", Ndonga, None, ["ndo"]),
    Neapolitan => ("nap", "Neapolitan", Neapolitan, None, ["那不勒斯语"]),
    Nepali => ("ne", "Nepali", Nepali, Some("npi_Deva"), ["nep", "npi", "尼泊尔语"]),
    NepaliIndia => ("ne-IN", "Nepali (India)", Nepali, None, []),
    Newari => ("new", "Newari", Newari, None, []),
    Ngaju => ("nij", "Ngaju", Ngaju, None, []),
    Ngabere => ("gym", "Ngäbere", Ngabere, None, []),
    Nias => ("nia", "Nias", Nias, None, []),
    NigerianFulfulde => ("fuv", "Nigerian Fulfulde", NigerianFulfulde, Some("fuv_Latn"), []),
    NigerianPidgin => ("pcm", "Nigerian Pidgin", NigerianPidgin, None, ["Pidgin"]),
    Nimadi => ("noe", "Nimadi", Nimadi, None, []),
    Nogai => ("nog", "Nogai", Nogai, None, []),
    Norman => ("nrf", "Norman", Norman, None, ["诺曼语", "Jèrriais"]),
    NorthAzerbaijani => ("azj", "North Azerbaijani", NorthAzerbaijani, Some("azj_Latn"), []),
    NorthNdebele => ("nd", "North Ndebele", NorthNdebele, None, ["nde"]),
    NorthernEmbera => ("emp", "Northern Emberá", NorthernEmbera, None, []),
    NorthernKurdish => ("kmr", "Northern Kurdish", NorthernKurdish, Some("kmr_Latn"), ["北库尔德语"]),
    NorthernLuri => ("lrc", "Northern Luri", NorthernLuri, None, []),
    NorthernPastazaQuichua => ("qvz", "Northern Pastaza Quichua", NorthernPastazaQuichua, None, []),
    NorthernSami => ("se", "Northern Sami", NorthernSami, None, ["sme", "北萨米语"]),
    NorthernSamiFinland => ("se-FI", "Northern Sami (Finland)", NorthernSami, None, []),
    NorthernSamiSweden => ("se-SE", "Northern Sami (Sweden)", NorthernSami, None, []),
    NorthernSotho => ("nso", "Northern Sotho", NorthernSotho, Some("nso_Latn"), ["Pedi", "Sepedi"]),
    NorthernUzbek => ("uzn", "Northern Uzbek", NorthernUzbek, Some("uzn_Latn"), []),
    Norwegian => ("no", "Norwegian", Norwegian, None, ["nor", "挪威语"]),
    NorwegianNorway => ("no-NO", "Norwegian (Norway)", Norwegian, None, []),
    NorwegianBokmal => ("nb", "Norwegian Bokmål", NorwegianBokmal, Some("nob_Latn"), ["nob", "Norwegian Bokmal", "Norwegian (Bokmål)", "Norwegian (Bokmal)", "书面挪威语"]),
    NorwegianBokmalSvalbardJanMayen => ("nb-SJ", "Norwegian Bokmål (Svalbard & Jan Mayen)", NorwegianBokmal, None, []),
    NorwegianNynorsk => ("nn", "Norwegian Nynorsk", NorwegianNynorsk, Some("nno_Latn"), ["nno", "Norwegian (Nynorsk)", "新挪威语"]),
    Nuer => ("nus", "Nuer", Nuer, Some("nus_Latn"), []),
    NungVietNam => ("nut", "Nung (Viet Nam)", NungVietNam, None, []),
    Nyanja => ("ny", "Nyanja", Nyanja, Some("nya_Latn"), ["nya", "Chichewa", "齐切瓦语"]),
    Nyankole => ("nyn", "Nyankole", Nyankole, None, ["Nyankore"]),
    Nyungwe => ("nyu", "Nyungwe", Nyungwe, None, []),
    Nzima => ("nzi", "Nzima", Nzima, None, []),
    Obolo => ("ann", "Obolo", Obolo, None, []),
    Occitan => ("oc", "Occitan", Occitan, Some("oci_Latn"), ["oci", "奥克语"]),
    OccitanSpain => ("oc-ES", "Occitan (Spain)", Occitan, None, []),
    Odia => ("or", "Odia", Odia, Some("ory_Orya"), ["ori", "Oriya", "ory", "奥里亚语"]),
    Ojibwa => ("oj", "Ojibwa", Ojibwa, None, ["oji"]),
    OkpeSouthwesternEdo => ("oke", "Okpe (Southwestern Edo)", OkpeSouthwesternEdo, None, ["Okpe"]),
    OldEnglish => ("ang", "Old English", OldEnglish, None, ["Old English (ca. 450-1100)"]),
    Oromo => ("om", "Oromo", Oromo, None, ["orm", "奥罗莫语"]),
    OromoKenya => ("om-KE", "Oromo (Kenya)", Oromo, None, []),
    Ossetic => ("os", "Ossetic", Ossetic, None, ["oss", "Ossetian", "奥塞梯语"]),
    OsseticRussia => ("os-RU", "Ossetic (Russia)", Ossetic, None, []),
    PaiteChin => ("pck", "Paite Chin", PaiteChin, None, []),
    Palauan => ("pau", "Palauan", Palauan, None, []),
    Pali => ("pi", "Pali", Pali, None, ["pli"]),
    Pampanga => ("pam", "Pampanga", Pampanga, None, []),
    Pangasinan => ("pag", "Pangasinan", Pangasinan, Some("pag_Latn"), []),
    Papiamento => ("pap", "Papiamento", Papiamento, Some("pap_Latn"), ["帕皮阿门托语"]),
    Parauk => ("prk", "Parauk", Parauk, None, []),
    Pashto => ("ps", "Pashto", Pashto, None, ["pus", "普什图语"]),
    PashtoPakistan => ("ps-PK", "Pashto (Pakistan)", Pashto, None, []),
    PeripheralMongolian => ("mvf", "Peripheral Mongolian", PeripheralMongolian, None, ["Inner Mongolian"]),
    Persian => ("fa", "Persian", Persian, Some("pes_Arab"), ["fas", "per", "Farsi", "pes", "波斯语"]),
    PersianAfghanistan => ("fa-AF", "Persian (Afghanistan)", Persian, None, []),
    PersianIran => ("fa-IR", "Persian (Iran)", Persian, None, []),
    Pijin => ("pis", "Pijin", Pijin, None, []),
    PlateauMalagasy => ("plt", "Plateau Malagasy", PlateauMalagasy, Some("plt_Latn"), []),
    Pohnpeian => ("pon", "Pohnpeian", Pohnpeian, None, []),
    Polish => ("pl", "Polish", Polish, Some("pol_Latn"), ["pol", "波兰语"]),
    PolishPoland => ("pl-PL", "Polish (Poland)", Polish, None, []),
    Popti => ("jac", "Popti'", Popti, None, []),
    Portuguese => ("pt", "Portuguese", Portuguese, Some("por_Latn"), ["por", "葡萄牙语"]),
    PortugueseAngola => ("pt-AO", "Portuguese (Angola)", Portuguese, None, []),
    PortugueseBrazil => ("pt-BR", "Portuguese (Brazil)", Portuguese, None, ["Brazilian Portuguese", "Portuguese (Brazilian)"]),
    PortugueseCapeVerde => ("pt-CV", "Portuguese (Cape Verde)", Portuguese, None, []),
    PortugueseEquatorialGuinea => ("pt-GQ", "Portuguese (Equatorial Guinea)", Portuguese, None, []),
    PortugueseGuineaBissau => ("pt-GW", "Portuguese (Guinea-Bissau)", Portuguese, None, []),
    PortugueseLuxembourg => ("pt-LU", "Portuguese (Luxembourg)", Portuguese, None, []),
    PortugueseMacao => ("pt-MO", "Portuguese (Macao)", Portuguese, None, []),
    PortugueseMozambique => ("pt-MZ", "Portuguese (Mozambique)", Portuguese, None, []),
    PortuguesePortugal => ("pt-PT", "Portuguese (Portugal)", Portuguese, None, []),
    PortugueseSwitzerland => ("pt-CH", "Portuguese (Switzerland)", Portuguese, None, []),
    PortugueseSaoTomePrincipe => ("pt-ST", "Portuguese (São Tomé & Príncipe)", Portuguese, None, []),
    PortugueseTimorLeste => ("pt-TL", "Portuguese (Timor-Leste)", Portuguese, None, []),
    Punjabi => ("pa", "Punjabi", Punjabi, Some("pan_Guru"), ["pan", "旁遮普语"]),
    PunjabiArabic => ("pa-Arab", "Punjabi (Arabic)", Punjabi, None, []),
    PunjabiGurmukhi => ("pa-Guru", "Punjabi (Gurmukhi)", Punjabi, None, []),
    PunjabiIndia => ("pa-IN", "Punjabi (India)", Punjabi, None, []),
    Quechua => ("qu", "Quechua", Quechua, None, ["que"]),
    QuechuaBolivia => ("qu-BO", "Quechua (Bolivia)", Quechua, None, []),
    QuechuaEcuador => ("qu-EC", "Quechua (Ecuador)", Quechua, None, []),
    QueretaroOtomi => ("otq", "Querétaro Otomi", QueretaroOtomi, None, []),
    Rajasthani => ("raj", "Rajasthani", Rajasthani, None, []),
    Rakhine => ("rki", "Rakhine", Rakhine, None, []),
    Rawa => ("rwo", "Rawa", Rawa, None, []),
    Romanian => ("ro", "Romanian", Romanian, Some("ron_Latn"), ["ron", "rum", "罗马尼亚语"]),
    RomanianMoldova => ("ro-MD", "Romanian (Moldova)", Romanian, None, []),
    RomanianRomania => ("ro-RO", "Romanian (Romania)", Romanian, None, []),
    Romansh => ("rm", "Romansh", Romansh, None, ["roh", "罗曼什语"]),
    Romany => ("rom", "Romany", Romany, None, []),
    Rundi => ("rn", "Rundi", Rundi, Some("run_Latn"), ["run", "Kirundi", "隆迪语"]),
    Russian => ("ru", "Russian", Russian, Some("rus_Cyrl"), ["rus", "俄语"]),
    RussianBelarus => ("ru-BY", "Russian (Belarus)", Russian, None, []),
    RussianKazakhstan => ("ru-KZ", "Russian (Kazakhstan)", Russian, None, []),
    RussianKyrgyzstan => ("ru-KG", "Russian (Kyrgyzstan)", Russian, None, []),
    RussianMoldova => ("ru-MD", "Russian (Moldova)", Russian, None, []),
    RussianRussia => ("ru-RU", "Russian (Russia)", Russian, None, []),
    RussianUkraine => ("ru-UA", "Russian (Ukraine)", Russian, None, []),
    ReunionCreoleFrench => ("rcf", "Réunion Creole French", ReunionCreoleFrench, None, []),
    SgawKaren => ("ksw", "S'gaw Karen", SgawKaren, None, []),
    SabahMalay => ("msi", "Sabah Malay", SabahMalay, None, []),
    Sabu => ("hvn", "Sabu", Sabu, None, []),
    SaintLucianCreoleFrench => ("acf", "Saint Lucian Creole French", SaintLucianCreoleFrench, None, []),
    Samoan => ("sm", "Samoan", Samoan, Some("smo_Latn"), ["smo", "萨摩亚语"]),
    SanBlasKuna => ("cuk", "San Blas Kuna", SanBlasKuna, None, []),
    Sangir => ("sxn", "Sangir", Sangir, None, []),
    Sango => ("sg", "Sango", Sango, Some("sag_Latn"), ["sag"]),
    Sanskrit => ("sa", "Sanskrit", Sanskrit, Some("san_Deva"), ["san", "梵语"]),
    Santali => ("sat", "Santali", Santali, Some("sat_Beng"), []),
    Saraiki => ("skr", "Saraiki", Saraiki, None, []),
    Saramaccan => ("srm", "Saramaccan", Saramaccan, None, []),
    Sardinian => ("sc", "Sardinian", Sardinian, Some("srd_Latn"), ["srd"]),
    Saterfriesisch => ("stq", "Saterfriesisch", Saterfriesisch, None, []),
    ScottishGaelic => ("gd", "Scottish Gaelic", ScottishGaelic, Some("gla_Latn"), ["gla", "苏格兰盖尔语"]),
    Sena => ("seh", "Sena", Sena, None, []),
    Serbian => ("sr", "Serbian", Serbian, None, ["srp", "塞尔维亚语"]),
    SerbianCyrillic => ("sr-Cyrl", "Serbian (Cyrillic)", Serbian, Some("srp_Cyrl"), ["塞尔维亚语（西里尔字母）"]),
    SerbianCyrillicBosniaHerzegovina => ("sr-Cyrl-BA", "Serbian (Cyrillic, Bosnia & Herzegovina)", Serbian, None, []),
    SerbianCyrillicKosovo => ("sr-Cyrl-XK", "Serbian (Cyrillic, Kosovo)", Serbian, None, []),
    SerbianCyrillicMontenegro => ("sr-Cyrl-ME", "Serbian (Cyrillic, Montenegro)", Serbian, None, []),
    SerbianLatin => ("sr-Latn", "Serbian (Latin)", Serbian, None, ["塞尔维亚语（拉丁字母）"]),
    SerbianLatinBosniaHerzegovina => ("sr-Latn-BA", "Serbian (Latin, Bosnia & Herzegovina)", Serbian, None, []),
    SerbianLatinKosovo => ("sr-Latn-XK", "Serbian (Latin, Kosovo)", Serbian, None, []),
    SerbianLatinMontenegro => ("sr-Latn-ME", "Serbian (Latin, Montenegro)", Serbian, None, []),
    SerbianSerbia => ("sr-RS", "Serbian (Serbia)", Serbian, None, []),
    SerboCroatian => ("sh", "Serbo-Croatian", SerboCroatian, None, []),
    Serer => ("srr", "Serer", Serer, None, []),
    SeselwaCreoleFrench => ("crs", "Seselwa Creole French", SeselwaCreoleFrench, None, []),
    Shan => ("shn", "Shan", Shan, Some("shn_Mymr"), []),
    ShipiboConibo => ("shp", "Shipibo-Conibo", ShipiboConibo, None, []),
    Shona => ("sn", "Shona", Shona, Some("sna_Latn"), ["sna", "绍纳语"]),
    Shuar => ("jiv", "Shuar", Shuar, None, []),
    SichuanYi => ("ii", "Sichuan Yi", SichuanYi, None, ["iii"]),
    Sicilian => ("scn", "Sicilian", Sicilian, Some("scn_Latn"), []),
    Sidamo => ("sid", "Sidamo", Sidamo, None, []),
    Silesian => ("szl", "Silesian", Silesian, Some("szl_Latn"), []),
    SimpleEnglish => ("en-xx-simple", "Simple English", English, None, ["English (simple)"]),
    Simte => ("smt", "Simte", Simte, None, []),
    Sindhi => ("sd", "Sindhi", Sindhi, Some("snd_Arab"), ["snd", "信德语"]),
    SindhiArabic => ("sd-Arab", "Sindhi (Arabic)", Sindhi, None, []),
    SindhiDevanagari => ("sd-Deva", "Sindhi (Devanagari)", Sindhi, None, []),
    Sinhala => ("si", "Sinhala", Sinhala, Some("sin_Sinh"), ["sin", "僧伽罗语"]),
    Slovak => ("sk", "Slovak", Slovak, Some("slk_Latn"), ["slk", "slo", "斯洛伐克语"]),
    SlovakSlovakia => ("sk-SK", "Slovak (Slovakia)", Slovak, None, []),
    Slovenian => ("sl", "Slovenian", Slovenian, Some("slv_Latn"), ["slv", "斯洛文尼亚语"]),
    SlovenianSlovenia => ("sl-SI", "Slovenian (Slovenia)", Slovenian, None, []),
    Somali => ("so", "Somali", Somali, Some("som_Latn"), ["som", "索马里语"]),
    SomaliDjibouti => ("so-DJ", "Somali (Djibouti)", Somali, None, []),
    SomaliEthiopia => ("so-ET", "Somali (Ethiopia)", Somali, None, []),
    SomaliKenya => ("so-KE", "Somali (Kenya)", Somali, None, []),
    SouthAzerbaijani => ("azb", "South Azerbaijani", SouthAzerbaijani, Some("azb_Arab"), ["南阿塞拜疆语"]),
    SouthBolivianQuechua => ("quh", "South Bolivian Quechua", SouthBolivianQuechua, None, []),
    SouthLevantineArabic => ("ajp", "South Levantine Arabic", SouthLevantineArabic, Some("ajp_Arab"), []),
    SouthNdebele => ("nr", "South Ndebele", SouthNdebele, None, ["nbl"]),
    SouthernAltai => ("alt", "Southern Altai", SouthernAltai, None, []),
    SouthernKurdish => ("sdh", "Southern Kurdish", SouthernKurdish, None, ["南库尔德语"]),
    SouthernLuri => ("luz", "Southern Luri", SouthernLuri, None, []),
    SouthernPashto => ("pbt", "Southern Pashto", SouthernPashto, Some("pbt_Arab"), []),
    SouthernPastazaQuechua => ("qup", "Southern Pastaza Quechua", SouthernPastazaQuechua, None, []),
    SouthernSotho => ("st", "Southern Sotho", SouthernSotho, Some("sot_Latn"), ["sot", "Sesotho", "南索托语"]),
    SouthernSothoLesotho => ("st-LS", "Southern Sotho (Lesotho)", SouthernSotho, None, []),
    SouthwesternDinka => ("dik", "Southwestern Dinka", SouthwesternDinka, Some("dik_Latn"), []),
    Spanish => ("es", "Spanish", Spanish, Some("spa_Latn"), ["spa", "西班牙语"]),
    SpanishArgentina => ("es-AR", "Spanish (Argentina)", Spanish, None, []),
    SpanishBelize => ("es-BZ", "Spanish (Belize)", Spanish, None, []),
    SpanishBolivia => ("es-BO", "Spanish (Bolivia)", Spanish, None, []),
    SpanishBrazil => ("es-BR", "Spanish (Brazil)", Spanish, None, []),
    SpanishCanaryIslands => ("es-IC", "Spanish (Canary Islands)", Spanish, None, []),
    SpanishCeutaMelilla => ("es-EA", "Spanish (Ceuta & Melilla)", Spanish, None, []),
    SpanishChile => ("es-CL", "Spanish (Chile)", Spanish, None, []),
    SpanishColombia => ("es-CO", "Spanish (Colombia)", Spanish, None, []),
    SpanishCostaRica => ("es-CR", "Spanish (Costa Rica)", Spanish, None, []),
    SpanishCuba => ("es-CU", "Spanish (Cuba)", Spanish, None, []),
    SpanishDominicanRepublic => ("es-DO", "Spanish (Dominican Republic)", Spanish, None, []),
    SpanishEcuador => ("es-EC", "Spanish (Ecuador)", Spanish, None, []),
    SpanishElSalvador => ("es-SV", "Spanish (El Salvador)", Spanish, None, []),
    SpanishEquatorialGuinea => ("es-GQ", "Spanish (Equatorial Guinea)", Spanish, None, []),
    SpanishGuatemala => ("es-GT", "Spanish (Guatemala)", Spanish, None, []),
    SpanishHonduras => ("es-HN", "Spanish (Honduras)", Spanish, None, []),
    SpanishLatinAmerica => ("es-419", "Spanish (Latin America)", Spanish, None, ["Latin American Spanish"]),
    SpanishMexico => ("es-MX", "Spanish (Mexico)", Spanish, None, []),
    SpanishNicaragua => ("es-NI", "Spanish (Nicaragua)", Spanish, None, []),
    SpanishPanama => ("es-PA", "Spanish (Panama)", Spanish, None, []),
    SpanishParaguay => ("es-PY", "Spanish (Paraguay)", Spanish, None, []),
    SpanishPeru => ("es-PE", "Spanish (Peru)", Spanish, None, []),
    SpanishPhilippines => ("es-PH", "Spanish (Philippines)", Spanish, None, []),
    SpanishPuertoRico => ("es-PR", "Spanish (Puerto Rico)", Spanish, None, []),
    SpanishSpain => ("es-ES", "Spanish (Spain)", Spanish, None, []),
    SpanishUnitedStates => ("es-US", "Spanish (United States)", Spanish, None, []),
    SpanishUruguay => ("es-UY", "Spanish (Uruguay)", Spanish, None, []),
    SpanishVenezuela => ("es-VE", "Spanish (Venezuela)", Spanish, None, []),
    SrananTongo => ("srn", "Sranan Tongo", SrananTongo, None, []),
    SudaneseArabic => ("apd", "Sudanese Arabic", SudaneseArabic, None, []),
    Sundanese => ("su", "Sundanese", Sundanese, Some("sun_Latn"), ["sun", "巽他语"]),
    SundaneseLatin => ("su-Latn", "Sundanese (Latin)", Sundanese, None, []),
    Sunwar => ("suz", "Sunwar", Sunwar, None, []),
    SupyireSenoufo => ("spp", "Supyire Senoufo", SupyireSenoufo, None, []),
    Surjapuri => ("sjp", "Surjapuri", Surjapuri, None, []),
    Susu => ("sus", "Susu", Susu, None, []),
    Swahili => ("sw", "Swahili", Swahili, Some("swh_Latn"), ["swa", "swh", "Kiswahili", "斯瓦希里语"]),
    SwahiliCongoKinshasa => ("sw-CD", "Swahili (Congo - Kinshasa)", Swahili, None, []),
    SwahiliKenya => ("sw-KE", "Swahili (Kenya)", Swahili, None, []),
    SwahiliTanzania => ("sw-TZ", "Swahili (Tanzania)", Swahili, None, []),
    SwahiliUganda => ("sw-UG", "Swahili (Uganda)", Swahili, None, []),
    Swati => ("ss", "Swati", Swati, Some("ssw_Latn"), ["ssw"]),
    SwatiEswatini => ("ss-SZ", "Swati (Eswatini)", Swati, None, []),
    Swedish => ("sv", "Swedish", Swedish, Some("swe_Latn"), ["swe", "瑞典语"]),
    SwedishFinland => ("sv-FI", "Swedish (Finland)", Swedish, None, []),
    SwedishSweden => ("sv-SE", "Swedish (Sweden)", Swedish, None, []),
    SwedishAlandIslands => ("sv-AX", "Swedish (Åland Islands)", Swedish, None, []),
    SwissGerman => ("gsw", "Swiss German", SwissGerman, None, ["瑞士德语"]),
    Sylheti => ("syl", "Sylheti", Sylheti, None, []),
    Syriac => ("syr", "Syriac", Syriac, None, []),
    TaizziAdeniArabic => ("acq", "Ta'izzi-Adeni Arabic", TaizziAdeniArabic, Some("acq_Arab"), ["Ta’izzi-Adeni Arabic"]),
    Tabassaran => ("tab", "Tabassaran", Tabassaran, None, []),
    Tachelhit => ("shi", "Tachelhit", Tachelhit, None, []),
    Tagalog => ("tl", "Tagalog", Tagalog, Some("tgl_Latn"), ["tgl"]),
    Tahitian => ("ty", "Tahitian", Tahitian, None, ["tah"]),
    Tajik => ("tg", "Tajik", Tajik, Some("tgk_Cyrl"), ["tgk", "塔吉克语"]),
    Takestani => ("tks", "Takestani", Takestani, None, []),
    Tamasheq => ("taq", "Tamasheq", Tamasheq, Some("taq_Latn"), ["Tamasheq (Latin)"]),
    TamasheqTifinagh => ("taq-Tfng", "Tamasheq (Tifinagh)", Tamasheq, Some("taq_Tfng"), []),
    Tamil => ("ta", "Tamil", Tamil, Some("tam_Taml"), ["tam", "泰米尔语"]),
    TamilIndia => ("ta-IN", "Tamil (India)", Tamil, None, []),
    TamilMalaysia => ("ta-MY", "Tamil (Malaysia)", Tamil, None, []),
    TamilSingapore => ("ta-SG", "Tamil (Singapore)", Tamil, None, []),
    TamilSriLanka => ("ta-LK", "Tamil (Sri Lanka)", Tamil, None, []),
    TandroyMahafalyMalagasy => ("tdx", "Tandroy-Mahafaly Malagasy", TandroyMahafalyMalagasy, None, []),
    Tatar => ("tt", "Tatar", Tatar, Some("tat_Cyrl"), ["tat", "鞑靼语"]),
    Tausug => ("tsg", "Tausug", Tausug, None, []),
    Telugu => ("te", "Telugu", Telugu, Some("tel_Telu"), ["tel", "泰卢固语"]),
    TeluguIndia => ("te-IN", "Telugu (India)", Telugu, None, []),
    Termanu => ("twu", "Termanu", Termanu, None, []),
    Teso => ("teo", "Teso", Teso, None, []),
    Tetela => ("tll", "Tetela", Tetela, None, []),
    Tetum => ("tet", "Tetum", Tetum, None, []),
    Thai => ("th", "Thai", Thai, Some("tha_Thai"), ["tha", "泰语"]),
    ThaiThailand => ("th-TH", "Thai (Thailand)", Thai, None, []),
    Tibetan => ("bo", "Tibetan", Tibetan, Some("bod_Tibt"), ["bod", "tib", "藏语"]),
    TibetanIndia => ("bo-IN", "Tibetan (India)", Tibetan, None, []),
    Ticuna => ("tca", "Ticuna", Ticuna, None, []),
    Tigrinya => ("ti", "Tigrinya", Tigrinya, Some("tir_Ethi"), ["tir", "提格利尼亚语"]),
    TigrinyaEritrea => ("ti-ER", "Tigrinya (Eritrea)", Tigrinya, None, []),
    Tiv => ("tiv", "Tiv", Tiv, None, []),
    Tojolabal => ("toj", "Tojolabal", Tojolabal, None, []),
    TokPisin => ("tpi", "Tok Pisin", TokPisin, Some("tpi_Latn"), []),
    Tongan => ("to", "Tongan", Tongan, None, ["ton"]),
    TorajaSadan => ("sda", "Toraja-Sa'dan", TorajaSadan, None, []),
    ToskAlbanian => ("als", "Tosk Albanian", ToskAlbanian, Some("als_Latn"), []),
    MongolianTraditional => ("mn-Mong", "Traditional Mongolian", Mongolian, None, ["传统蒙古语"]),
    MongolianTraditionalMongolia => ("mn-Mong-MN", "Traditional Mongolian (Mongolia)", Mongolian, None, []),
    Tsonga => ("ts", "Tsonga", Tsonga, Some("tso_Latn"), ["tso"]),
    Tswa => ("tsc", "Tswa", Tswa, None, []),
    Tswana => ("tn", "Tswana", Tswana, Some("tsn_Latn"), ["tsn", "Setswana"]),
    TswanaBotswana => ("tn-BW", "Tswana (Botswana)", Tswana, None, []),
    Tulu => ("tcy", "Tulu", Tulu, None, []),
    Tumbuka => ("tum", "Tumbuka", Tumbuka, Some("tum_Latn"), []),
    TunisianArabic => ("aeb", "Tunisian Arabic", TunisianArabic, Some("aeb_Arab"), []),
    Turkish => ("tr", "Turkish", Turkish, Some("tur_Latn"), ["tur", "土耳其语"]),
    TurkishCyprus => ("tr-CY", "Turkish (Cyprus)", Turkish, None, []),
    TurkishTurkiye => ("tr-TR", "Turkish (Türkiye)", Turkish, None, []),
    Turkmen => ("tk", "Turkmen", Turkmen, Some("tuk_Latn"), ["tuk", "土库曼语"]),
    Tuvalu => ("tvl", "Tuvalu", Tuvalu, None, []),
    Tuvinian => ("tyv", "Tuvinian", Tuvinian, None, []),
    Twi => ("tw", "Twi", Twi, Some("twi_Latn"), []),
    Tzutujil => ("tzj", "Tz'utujil", Tzutujil, None, []),
    Tzeltal => ("tzh", "Tzeltal", Tzeltal, None, []),
    Tzotzil => ("tzo", "Tzotzil", Tzotzil, None, []),
    Tay => ("tyz", "Tày", Tay, None, []),
    Udmurt => ("udm", "Udmurt", Udmurt, None, []),
    Ukrainian => ("uk", "Ukrainian", Ukrainian, Some("ukr_Cyrl"), ["ukr", "乌克兰语"]),
    UkrainianUkraine => ("uk-UA", "Ukrainian (Ukraine)", Ukrainian, None, []),
    Uma => ("ppk", "Uma", Uma, None, []),
    UmbuUngu => ("ubu", "Umbu-Ungu", UmbuUngu, None, []),
    Umbundu => ("umb", "Umbundu", Umbundu, Some("umb_Latn"), []),
    UpperSorbian => ("hsb", "Upper Sorbian", UpperSorbian, None, ["上索布语"]),
    Urdu => ("ur", "Urdu", Urdu, Some("urd_Arab"), ["urd", "Urdu (Arabic script)", "乌尔都语", "乌尔都语（阿拉伯字母）"]),
    UrduIndia => ("ur-IN", "Urdu (India)", Urdu, None, []),
    UrduLatin => ("ur-Latn", "Urdu (Latin)", Urdu, None, ["乌尔都语（拉丁字母）"]),
    UrduPakistan => ("ur-PK", "Urdu (Pakistan)", Urdu, None, []),
    Urhobo => ("urh", "Urhobo", Urhobo, None, []),
    Uyghur => ("ug", "Uyghur", Uyghur, Some("uig_Arab"), ["uig", "Uighur", "维吾尔语"]),
    Uzbek => ("uz", "Uzbek", Uzbek, None, ["uzb", "乌兹别克语"]),
    UzbekArabic => ("uz-Arab", "Uzbek (Arabic)", Uzbek, None, []),
    UzbekCyrillic => ("uz-Cyrl", "Uzbek (Cyrillic)", Uzbek, None, ["乌兹别克语（西里尔字母）"]),
    UzbekLatin => ("uz-Latn", "Uzbek (Latin)", Uzbek, None, ["乌兹别克语（拉丁字母）"]),
    Venda => ("ve", "Venda", Venda, None, ["ven"]),
    Venetian => ("vec", "Venetian", Venetian, Some("vec_Latn"), []),
    Vietnamese => ("vi", "Vietnamese", Vietnamese, Some("vie_Latn"), ["vie", "越南语"]),
    VietnameseVietnam => ("vi-VN", "Vietnamese (Vietnam)", Vietnamese, None, []),
    Volapuk => ("vo", "Volapük", Volapuk, None, ["vol", "Volapuk"]),
    Walloon => ("wa", "Walloon", Walloon, None, ["wln"]),
    Waray => ("war", "Waray", Waray, Some("war_Latn"), ["Waray (Philippines)", "瓦瑞语"]),
    Wayuu => ("guc", "Wayuu", Wayuu, None, []),
    Welsh => ("cy", "Welsh", Welsh, Some("cym_Latn"), ["cym", "wel", "威尔士语"]),
    WestCentralOromo => ("gaz", "West Central Oromo", WestCentralOromo, Some("gaz_Latn"), []),
    WesternArmenian => ("hyw", "Western Armenian", WesternArmenian, None, ["西亚美尼亚语"]),
    WesternFrisian => ("fy", "Western Frisian", WesternFrisian, None, ["fry", "Frisian", "西弗里西亚语"]),
    WesternKanjobal => ("knj", "Western Kanjobal", WesternKanjobal, None, []),
    WesternMari => ("mrj", "Western Mari", WesternMari, None, []),
    WhiteHmong => ("mww", "White Hmong", WhiteHmong, None, ["Hmong Daw", "白苗语"]),
    Wolaytta => ("wal", "Wolaytta", Wolaytta, None, []),
    Wolof => ("wo", "Wolof", Wolof, Some("wol_Latn"), ["wol"]),
    WounMeu => ("noa", "Woun Meu", WounMeu, None, []),
    WuChinese => ("wuu", "Wu Chinese", WuChinese, None, []),
    Xhosa => ("xh", "Xhosa", Xhosa, Some("xho_Latn"), ["xho", "科萨语"]),
    Yakut => ("sah", "Yakut", Yakut, None, ["雅库特语"]),
    Yao => ("yao", "Yao", Yao, None, []),
    Yapese => ("yap", "Yapese", Yapese, None, []),
    Yiddish => ("yi", "Yiddish", Yiddish, None, ["yid", "ji", "意第绪语"]),
    Yoruba => ("yo", "Yoruba", Yoruba, Some("yor_Latn"), ["yor", "约鲁巴语"]),
    YorubaBenin => ("yo-BJ", "Yoruba (Benin)", Yoruba, None, []),
    Yucateco => ("yua", "Yucateco", Yucateco, None, []),
    Zande => ("zne", "Zande", Zande, None, ["Zande (individual language)"]),
    Zapotec => ("zap", "Zapotec", Zapotec, None, []),
    Zarma => ("dje", "Zarma", Zarma, None, []),
    Zaza => ("zza", "Zaza", Zaza, None, []),
    Zhuang => ("za", "Zhuang", Zhuang, None, ["zha"]),
    Zulu => ("zu", "Zulu", Zulu, Some("zul_Latn"), ["zul", "祖鲁语"]),
    ZuluSouthAfrica => ("zu-ZA", "Zulu (South Africa)", Zulu, None, []),
}

impl Language {
    /// Parse a provider spelling, code, FLORES tag, English name, or Chinese name.
    /// Ignore surrounding whitespace, ASCII case and '-' versus '_'.
    /// Unknown input returns None. Use parse_pair for fixed directions.
    pub fn parse_from(input: &str) -> Option<Self> {
        Self::lookup(input.trim())
    }

    const fn normalized(byte: u8) -> u8 {
        if byte == b'_' { b'-' } else { byte.to_ascii_lowercase() }
    }

    const fn matches_label(a: &str, b: &str) -> bool {
        if a.len() != b.len() {
            return false;
        }
        let mut i = 0;
        while i < a.len() {
            if Self::normalized(a.as_bytes()[i]) != Self::normalized(b.as_bytes()[i]) {
                return false;
            }
            i += 1;
        }
        true
    }

    // One immutable index for runtime and const parsing. Comparing the complete
    // normalized string after hashing keeps collisions from accepting bad input.
    const fn label_hash(label: &str) -> usize {
        let mut hash = 2166136261u32;
        let mut i = 0;
        while i < label.len() {
            hash ^= Self::normalized(label.as_bytes()[i]) as u32;
            hash = hash.wrapping_mul(16777619);
            i += 1;
        }
        hash as usize
    }

    const LABELS: &'static [Option<(&'static str, Language)>] = &{
        let mut table = [None; 4096];
        let mut i = 0;
        while i < Self::ALL.len() {
            let lang = Self::ALL[i];
            let item = lang.info();
            let mut j = 0;
            while j < 3 + item.aliases.len() {
                let label = match j {
                    0 => Some(item.code),
                    1 => Some(item.name),
                    2 => item.flores,
                    _ => Some(item.aliases[j - 3]),
                };
                j += 1;
                if let Some(label) = label {
                    let start = Self::label_hash(label) % table.len();
                    let mut slot = start;
                    loop {
                        match table[slot] {
                            None => {
                                table[slot] = Some((label, lang));
                                break;
                            }
                            Some((key, prior)) if Self::matches_label(label, key) => {
                                assert!(prior as usize == lang as usize, "ambiguous language label");
                                break;
                            }
                            _ => {
                                slot = (slot + 1) % table.len();
                                assert!(slot != start, "language lookup table is full");
                            }
                        }
                    }
                }
            }
            i += 1;
        }
        table
    };

    const fn lookup(input: &str) -> Option<Self> {
        let table = Self::LABELS;
        let start = Self::label_hash(input) % table.len();
        let mut slot = start;
        while let Some((label, lang)) = table[slot] {
            if Self::matches_label(input, label) {
                return Some(lang);
            }
            slot = (slot + 1) % table.len();
            if slot == start {
                break;
            }
        }
        None
    }

    /// Convert a static provider list. Skip unknown entries, keeping all valid
    /// languages in order, including duplicates. A malformed pair is skipped whole.
    /// Use try_from_codes for strict validation before accepting a new provider.
    pub fn from_codes(codes: &'static [&'static str]) -> &'static [Self] {
        Self::cached_list(codes).0
    }

    /// Return an error if any label or either side of a fixed pair is unknown.
    pub fn try_from_codes(
        codes: &'static [&'static str],
    ) -> Result<&'static [Self], ParseLanguageError> {
        let (languages, complete) = Self::cached_list(codes);
        if complete { Ok(languages) } else { Err(ParseLanguageError) }
    }

    // Cache completeness together with the list. A lenient call must never
    // hide a validation error on a subsequent strict call, or vice versa.
    // Only use bounded static provider lists. Their slices live for the process.
    fn cached_list(codes: &'static [&'static str]) -> (&'static [Self], bool) {
        use std::collections::HashMap;
        use std::sync::{Mutex, OnceLock};

        type Cache = HashMap<&'static [&'static str], (&'static [Language], bool)>;
        static LISTS: OnceLock<Mutex<Cache>> = OnceLock::new();

        if codes.is_empty() {
            return (&[], true);
        }
        let lists = LISTS.get_or_init(|| Mutex::new(HashMap::new()));
        let mut lists = lists.lock().unwrap_or_else(|err| err.into_inner());
        if let Some(&cached) = lists.get(codes) {
            return cached;
        }
        let mut parsed = Vec::with_capacity(codes.len());
        let mut complete = true;
        for &code in codes {
            if let Some(lang) = Self::parse_from(code) {
                parsed.push(lang);
            } else if let Some((source, target)) = Self::parse_pair(code) {
                parsed.push(source);
                parsed.push(target);
            } else {
                complete = false;
            }
        }

        // Retain a single shared allocation per distinct static list.
        let result: &'static [Language] = Box::leak(parsed.into_boxed_slice());
        lists.insert(codes, (result, complete));
        (result, complete)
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

    /// Return the first matching spelling, preserving the provider's case and separators.
    /// No fallback to a different region or script is performed.
    pub fn provider_value<'a>(self, languages: &[&'a str]) -> Option<&'a str> {
        languages.iter().copied().find(|s| Self::parse_from(s) == Some(self))
    }

    /// When both prompt languages are available, choose the matching name.
    /// For a code-only or single-language list, keep the original spelling.
    pub fn provider_value_for_prompt<'a>(
        self,
        languages: &[&'a str],
        chinese_prompt: bool,
    ) -> Option<&'a str> {
        let mut first = None;
        for &label in languages {
            if Self::parse_from(label) == Some(self) {
                let is_chinese_name = label.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c));
                if is_chinese_name == chinese_prompt {
                    return Some(label);
                }
                first.get_or_insert(label);
            }
        }
        first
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
