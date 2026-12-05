use forja_core::ModuleManifest;

use crate::RegistryBuilder;

/// A Forja module compiled into the binary: it declares its manifest and
/// registers models, extensions, methods and overrides.
pub trait Module: Send + Sync {
    fn manifest(&self) -> ModuleManifest;

    fn register(&self, registry: &mut RegistryBuilder);
}
