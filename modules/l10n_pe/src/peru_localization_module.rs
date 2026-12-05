use crisol_core::ModuleManifest;
use crisol_orm::{Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};

use crate::models::CountryStateUbigeo;

/// Registers the Peruvian extensions, data, views and translations.
pub struct PeruLocalizationModule;

impl PeruLocalizationModule {
    pub const NAME: &'static str = "l10n_pe";
    pub const DEPENDS: [&'static str; 1] = ["base"];
}

impl Module for PeruLocalizationModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(
            Self::NAME,
            env!("CARGO_PKG_VERSION"),
            "Peru: INEI ubigeo codes, Spanish (Peru) and the Peruvian sol",
        )
        .depends(&Self::DEPENDS)
        .shortdesc("Peru - Localization")
        .description("Peruvian departments with their INEI ubigeo codes, Spanish (Peru) and the Peruvian sol.")
        .author("Crisol")
        .category("Localization")
        .license("Other OSI approved licence")
        .icon("flag")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(CountryStateUbigeo::extension());
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![
            ModuleDataFile::new(
                "data/res_country_state_data.xml",
                include_str!("../data/res_country_state_data.xml"),
            ),
            ModuleDataFile::new(
                "data/l10n_pe_data.xml",
                include_str!("../data/l10n_pe_data.xml"),
            ),
            ModuleDataFile::new(
                "views/res_country_state_views.xml",
                include_str!("../views/res_country_state_views.xml"),
            ),
        ]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new("i18n/es.po", include_str!("../i18n/es.po")),
            ModuleTranslationFile::new("i18n/es_PE.po", include_str!("../i18n/es_PE.po")),
            ModuleTranslationFile::new("i18n/l10n_pe.pot", include_str!("../i18n/l10n_pe.pot")),
        ]
    }
}
