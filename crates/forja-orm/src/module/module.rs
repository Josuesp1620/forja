use forja_core::ModuleManifest;

use super::{ModuleDataFile, ModuleTranslationFile};
use crate::RegistryBuilder;

/// A Forja module compiled into the binary: it declares its manifest and
/// registers models, extensions, methods and overrides.
pub trait Module: Send + Sync {
    fn manifest(&self) -> ModuleManifest;

    fn register(&self, registry: &mut RegistryBuilder);

    /// Data files (views, records) in load order. Compiled modules embed them with `include_str!`.
    fn data_files(&self) -> Vec<ModuleDataFile> {
        Vec::new()
    }

    /// Translations of the module's labels, one `.po` file per language.
    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        Vec::new()
    }
}
