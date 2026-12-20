
pub struct Prompter;

impl Prompter {
    
    pub fn translate_system() -> String {
        include_str!("../prompts/system/default.md").to_string()
    }
    
    pub fn detect_system() -> String {
        include_str!("../prompts/detection/text-detection.md").to_string()
    }
    
    pub fn list_all() -> String {
        include_str!("../prompts/detection/list-languages.md").to_string()
    }
    
    pub fn detect_template(text: &str) -> String {
        include_str!("../prompts/template/detect.tpl")
            .replace("[TEXT]", text)
    }
    
    pub fn translate_template(source_lang: &str, target_lang: &str, text: &str) -> String {
        include_str!("../prompts/template/translate.tpl")
            .replace("[SOURCE_LANG]", source_lang)
            .replace("[TARGET_LANG]", target_lang)
            .replace("[TEXT]", text)
    }

}

pub struct Engine {

}

impl Engine {

    pub fn new() -> Self {
        Self {

        }
    }

}