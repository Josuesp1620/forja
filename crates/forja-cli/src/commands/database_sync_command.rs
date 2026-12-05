use std::sync::Arc;

use forja_orm::{Environment, RegistryBuilder, SchemaSynchronizer};
use sqlx::postgres::PgPoolOptions;

use crate::module_catalog::ModuleCatalog;

/// `forja db-sync`: aligns the database schema with the installed modules.
pub struct DatabaseSyncCommand;

impl DatabaseSyncCommand {
    pub async fn run(
        database_url: &str,
        modules: &[String],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let registry = Arc::new(RegistryBuilder::build(
            &ModuleCatalog::available(),
            modules,
        )?);
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(database_url)
            .await?;
        let mut environment = Environment::begin(registry, &pool).await?;
        let report = SchemaSynchronizer::synchronize(&mut environment).await?;
        environment.commit().await?;
        println!("tables created: {}", report.tables_created.join(", "));
        println!("columns added: {}", report.columns_added.len());
        println!(
            "foreign keys added: {}, indexes ensured: {}",
            report.foreign_keys_added, report.indexes_ensured
        );
        Ok(())
    }
}
