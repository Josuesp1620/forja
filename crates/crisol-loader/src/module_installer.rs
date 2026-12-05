use std::collections::HashMap;

use crisol_orm::{Environment, Module, SchemaSynchronizer};

use crate::{
    DataFileLoader, InstallReport, LanguageInstaller, LoaderError, ModelReflector, ModuleRecorder,
    TranslationCatalog, TranslationOverwrite,
};

/// Installs or updates the registry's modules in one transaction: schema,
/// model reflection (`ir.model`, `ir.model.fields`), `ir.module.module`
/// rows, then for each module in dependency order its
/// data files and its terms in every active language. A language a module
/// activates also gets the terms of the modules loaded before it.
pub struct ModuleInstaller;

impl ModuleInstaller {
    pub async fn install(
        environment: &mut Environment,
        available: &[&dyn Module],
    ) -> Result<InstallReport, LoaderError> {
        let mut report = InstallReport {
            schema: SchemaSynchronizer::synchronize(environment).await?,
            ..InstallReport::default()
        };
        let modules: HashMap<String, &dyn Module> = available
            .iter()
            .map(|module| (module.manifest().name, *module))
            .collect();
        ModelReflector::reflect(environment).await?;
        let catalog = TranslationCatalog::from_modules(available)?;
        let mut languages = LanguageInstaller::active_codes(environment).await?;
        let order = environment.registry().module_order().to_vec();
        for name in order {
            let module = modules
                .get(&name)
                .ok_or_else(|| LoaderError::UnknownExternalIdentifier(name.clone()))?;
            ModuleRecorder::record(environment, &module.manifest()).await?;
            for file in module.data_files() {
                let (created, updated) = DataFileLoader::load(environment, &name, &file).await?;
                report.records_created += created;
                report.records_updated += updated;
            }
            let active = LanguageInstaller::active_codes(environment).await?;
            let activated: Vec<String> = active
                .iter()
                .filter(|code| !languages.contains(code))
                .cloned()
                .collect();
            LanguageInstaller::load_terms(
                environment,
                &catalog,
                &report.modules,
                &activated,
                TranslationOverwrite::UpdatableRecords,
            )
            .await?;
            LanguageInstaller::load_terms(
                environment,
                &catalog,
                std::slice::from_ref(&name),
                &active,
                TranslationOverwrite::UpdatableRecords,
            )
            .await?;
            languages = active;
            report.modules.push(name);
        }
        Ok(report)
    }
}
