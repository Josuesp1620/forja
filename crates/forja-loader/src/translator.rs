use std::collections::HashMap;

use forja_orm::Module;

use crate::PoCatalog;

/// Translates source labels (field strings, menu names, view texts) using
/// the `.po` files of the loaded modules. Later modules win, like Odoo.
#[derive(Debug, Default)]
pub struct Translator {
    catalogs: HashMap<String, HashMap<String, String>>,
}

impl Translator {
    pub fn from_modules(modules: &[&dyn Module], load_order: &[String]) -> Self {
        let mut translator = Self::default();
        for name in load_order {
            let Some(module) = modules
                .iter()
                .find(|module| &module.manifest().name == name)
            else {
                continue;
            };
            for file in module.translation_files() {
                translator
                    .catalogs
                    .entry(file.language)
                    .or_default()
                    .extend(PoCatalog::parse(&file.content));
            }
        }
        translator
    }

    /// `es_PE` falls back to `es`; unknown texts come back unchanged.
    pub fn translate(&self, language: &str, text: &str) -> String {
        let base_language = language.split('_').next().unwrap_or(language);
        [language, base_language]
            .iter()
            .filter_map(|candidate| self.catalogs.get(*candidate))
            .find_map(|catalog| catalog.get(text))
            .cloned()
            .unwrap_or_else(|| text.to_owned())
    }
}
