use forja_core::ModuleManifest;
use forja_orm::{Module, ModuleDataFile, RegistryBuilder};

use crate::models::{Company, ExternalIdentifier, InstalledModule, Partner, View};

/// Registers the base models, methods and views.
pub struct BaseModule;

impl BaseModule {
    pub const NAME: &'static str = "base";
}

impl Module for BaseModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(
            Self::NAME,
            env!("CARGO_PKG_VERSION"),
            "Companies, contacts and system models",
        )
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(InstalledModule::definition());
        registry.model(ExternalIdentifier::definition());
        registry.model(View::definition());
        registry.model(Company::definition());
        registry.model(Partner::definition());
        Partner::register_methods(registry);
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![ModuleDataFile::new(
            "views/partner_views.xml",
            include_str!("../views/partner_views.xml"),
        )]
    }
}
