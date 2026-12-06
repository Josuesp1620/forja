use std::sync::Arc;

use crisol_loader::ModuleInstaller;
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, Module, Registry, RegistryBuilder};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Executor};

/// A fresh database with `base` installed, created on the dev PostgreSQL
/// from DATABASE_URL.
pub struct BaseDatabase {
    pub pool: PgPool,
    pub registry: Arc<Registry>,
}

impl BaseDatabase {
    pub async fn create(name: &str) -> Self {
        Self::create_with(name, &[], BaseModule::NAME).await
    }

    /// Installs `requested` (and what it depends on) among base and `extra`.
    pub async fn create_with(name: &str, extra: &[&dyn Module], requested: &str) -> Self {
        let url =
            std::env::var("DATABASE_URL").expect("DATABASE_URL must point to the dev database");
        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .expect("connect to dev database");
        let database = format!(
            "{}_{name}",
            std::env::var("CRISOL_TEST_DATABASE_PREFIX")
                .unwrap_or_else(|_| "crisol_test".to_owned())
        );
        admin
            .execute(AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS {database} WITH (FORCE)"
            )))
            .await
            .unwrap();
        admin
            .execute(AssertSqlSafe(format!("CREATE DATABASE {database}")))
            .await
            .unwrap();
        let (base_url, _) = url.rsplit_once('/').unwrap();
        let pool = PgPoolOptions::new()
            .max_connections(4)
            .connect(&format!("{base_url}/{database}"))
            .await
            .unwrap();
        let mut modules: Vec<&dyn Module> = vec![&BaseModule];
        modules.extend(extra);
        let registry = Arc::new(
            RegistryBuilder::build(&modules, &[requested.to_owned()]).expect("registry builds"),
        );
        let database = Self { pool, registry };
        let mut environment = database.environment().await;
        ModuleInstaller::install(&mut environment, &modules)
            .await
            .expect("base installs");
        environment.commit().await.unwrap();
        database
    }

    pub async fn environment(&self) -> Environment {
        Environment::begin(self.registry.clone(), &self.pool)
            .await
            .unwrap()
    }
}
