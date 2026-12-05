use std::collections::HashMap;

use forja_core::{DomainParser, FieldValues};
use forja_orm::{Environment, Module, SchemaSynchronizer, SearchOptions};
use serde_json::json;

use crate::{DataFileLoader, InstallReport, LoaderError};

/// Installs or updates the registry's modules in one transaction: schema,
/// `ir.module.module` rows, then every data file in dependency order.
pub struct ModuleInstaller;

impl ModuleInstaller {
    pub const MODULE_MODEL: &'static str = "ir.module.module";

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
        let order = environment.registry().module_order().to_vec();
        for name in order {
            let module = modules
                .get(&name)
                .ok_or_else(|| LoaderError::UnknownExternalIdentifier(name.clone()))?;
            Self::record_module(environment, *module).await?;
            for file in module.data_files() {
                let (created, updated) = DataFileLoader::load(environment, &name, &file).await?;
                report.records_created += created;
                report.records_updated += updated;
            }
            report.modules.push(name);
        }
        Ok(report)
    }

    async fn record_module(
        environment: &mut Environment,
        module: &dyn Module,
    ) -> Result<(), LoaderError> {
        let manifest = module.manifest();
        let values = FieldValues::new()
            .with("name", manifest.name.as_str())
            .with("version", manifest.version.as_str())
            .with("summary", manifest.summary.as_str())
            .with("state", "installed");
        let domain = DomainParser::parse(&json!([["name", "=", manifest.name]]))?;
        let existing = environment
            .search(Self::MODULE_MODEL, &domain, &SearchOptions::new())
            .await?;
        if existing.is_empty() {
            environment.create(Self::MODULE_MODEL, vec![values]).await?;
        } else {
            existing.write(environment, values).await?;
        }
        Ok(())
    }
}
