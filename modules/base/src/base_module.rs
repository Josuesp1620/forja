use std::sync::Arc;

use forja_core::ModuleManifest;
use forja_orm::{MethodDefinition, MethodExposure, Module, RegistryBuilder};

use crate::methods::ArchivePartners;
use crate::models::{CompanyModel, PartnerModel};

/// Registers the base models and methods.
pub struct BaseModule;

impl BaseModule {
    pub const NAME: &'static str = "base";
}

impl Module for BaseModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(
            Self::NAME,
            env!("CARGO_PKG_VERSION"),
            "Companies and contacts",
        )
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(CompanyModel::definition());
        registry.model(PartnerModel::definition());
        registry.method(
            PartnerModel::NAME,
            ArchivePartners::NAME,
            MethodDefinition::new(
                Arc::new(ArchivePartners),
                MethodExposure::Write,
                "Archive the contacts",
            ),
        );
    }
}
