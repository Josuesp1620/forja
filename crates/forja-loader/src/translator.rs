use std::collections::HashMap;

use forja_orm::Module;

use crate::{LoaderError, PoReader, TranslationFileChain};

/// Translates source labels (field strings, menu names, view texts) using
/// the `.po` files of the loaded modules. Later modules win, like Odoo.
#[derive(Debug, Default)]
pub struct Translator {
    catalogs: HashMap<String, HashMap<String, String>>,
}

impl Translator {
    pub fn from_modules(
        modules: &[&dyn Module],
        load_order: &[String],
    ) -> Result<Self, LoaderError> {
        let mut translator = Self::default();
        for name in load_order {
            let Some(module) = modules
                .iter()
                .find(|module| &module.manifest().name == name)
            else {
                continue;
            };
            for file in module.translation_files() {
                let Some(language) = file.language() else {
                    continue;
                };
                let path = format!("{name}/{}", file.path);
                let catalog = translator.catalogs.entry(language.to_owned()).or_default();
                for entry in PoReader::read(&path, &file.content)?.entries {
                    if entry.is_translated() {
                        catalog.insert(entry.source, entry.translation);
                    }
                }
            }
        }
        Ok(translator)
    }

    /// The most specific file of the language chain wins (`es_PE`, then
    /// `es_419`, then `es`); unknown texts come back unchanged.
    pub fn translate(&self, language: &str, text: &str) -> String {
        TranslationFileChain::languages(language)
            .iter()
            .rev()
            .filter_map(|candidate| self.catalogs.get(candidate))
            .find_map(|catalog| catalog.get(text))
            .cloned()
            .unwrap_or_else(|| text.to_owned())
    }
}
