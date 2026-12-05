use std::path::Path;

use forja_loader::{AddonsDirectory, DeclarativeModule, LoaderError};
use forja_module_base::BaseModule;
use forja_module_l10n_pe::PeruLocalizationModule;
use forja_orm::Module;

/// Modules available to this binary: the compiled ones plus the XML-only
/// modules found in the addons path.
pub struct ModuleCatalog {
    declarative: Vec<DeclarativeModule>,
}

impl ModuleCatalog {
    pub fn load(addons_path: Option<&Path>) -> Result<Self, LoaderError> {
        let declarative = match addons_path {
            Some(path) => AddonsDirectory::scan(path)?,
            None => Vec::new(),
        };
        Ok(Self { declarative })
    }

    pub fn modules(&self) -> Vec<&dyn Module> {
        let mut modules: Vec<&dyn Module> = vec![&BaseModule, &PeruLocalizationModule];
        modules.extend(self.declarative.iter().map(|module| module as &dyn Module));
        modules
    }
}
