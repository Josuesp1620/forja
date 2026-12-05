/// A gettext `.po` file of a module, e.g. `i18n/es.po` for `es`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleTranslationFile {
    pub language: String,
    pub content: String,
}

impl ModuleTranslationFile {
    pub fn new(language: &str, content: &str) -> Self {
        Self {
            language: language.to_owned(),
            content: content.to_owned(),
        }
    }
}
