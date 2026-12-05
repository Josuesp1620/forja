use std::sync::Arc;

use crisol_orm::{Environment, Module, Registry, RegistryBuilder, SchemaSynchronizer};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Executor};

/// A fresh database per test, created on the dev PostgreSQL from DATABASE_URL.
pub struct TestDatabase {
    pub pool: PgPool,
    pub registry: Arc<Registry>,
}

impl TestDatabase {
    pub async fn create(name: &str, modules: &[&dyn Module], requested: &[&str]) -> Self {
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
        let requested: Vec<String> = requested.iter().map(|name| (*name).to_owned()).collect();
        let registry =
            Arc::new(RegistryBuilder::build(modules, &requested).expect("registry builds"));
        let database = Self { pool, registry };
        let mut environment = database.environment().await;
        SchemaSynchronizer::synchronize(&mut environment)
            .await
            .expect("schema synchronizes");
        environment.commit().await.unwrap();
        database
    }

    pub async fn environment(&self) -> Environment {
        Environment::begin(self.registry.clone(), &self.pool)
            .await
            .unwrap()
    }
}
