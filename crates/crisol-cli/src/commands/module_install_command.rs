use std::sync::Arc;

use crisol_loader::ModuleInstaller;
use crisol_orm::{Environment, RegistryBuilder};
use sqlx::postgres::PgPoolOptions;

use crate::module_catalog::ModuleCatalog;

/// `crisol module-install sale,stock`: one transaction, all or nothing.
pub struct ModuleInstallCommand;

impl ModuleInstallCommand {
    pub async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        modules: &[String],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let available = catalog.modules();
        let registry = Arc::new(RegistryBuilder::build(&available, modules)?);
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(database_url)
            .await?;
        let mut environment = Environment::begin(registry, &pool).await?;
        let report = ModuleInstaller::install(&mut environment, &available).await?;
        environment.commit().await?;
        println!("modules: {}", report.modules.join(", "));
        println!(
            "tables created: {}, columns added: {}",
            report.schema.tables_created.len(),
            report.schema.columns_added.len()
        );
        println!(
            "records created: {}, updated: {}",
            report.records_created, report.records_updated
        );
        Ok(())
    }
}
