use std::collections::HashMap;

use forja_orm::Module;

use crate::{LoaderError, ModuleTranslations};

/// The translation files of every available module, parsed once: the
/// source of record translations loaded into the database and of the
/// server's code messages, read at runtime (Odoo `code_translations`).
#[derive(Debug, Clone, Default)]
pub struct TranslationCatalog {
    modules: HashMap<String, ModuleTranslations>,
}

impl TranslationCatalog {
    pub fn from_modules(modules: &[&dyn Module]) -> Result<Self, LoaderError> {
        let mut catalog = Self::default();
        for module in modules {
            let name = module.manifest().name;
            let translations = ModuleTranslations::parse(&name, module.translation_files())?;
            catalog.modules.insert(name, translations);
        }
        Ok(catalog)
    }

    pub fn module(&self, name: &str) -> Option<&ModuleTranslations> {
        self.modules.get(name)
    }

    /// A server message of a module in a language; the source text when untranslated.
    pub fn code_message(&self, module: &str, language: &str, source: &str) -> String {
        self.modules
            .get(module)
            .and_then(|translations| translations.code_message(language, source))
            .unwrap_or(source)
            .to_owned()
    }
}
