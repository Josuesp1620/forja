use std::sync::Arc;

use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_loader::ModuleInstaller;
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, Module, Registry, RegistryBuilder, SearchOptions};
use crisol_security::{PermissionEngine, PermissionPolicy, UserContextLoader};
use serde_json::json;
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Executor};

use super::PartnerReviewModule;

/// A database with `base` (and a test module adding a named permission to
/// contacts) installed, users and groups made on demand, and
/// one permission engine shared by every environment, as in the server.
pub struct PermissionFixture {
    pub pool: PgPool,
    pub registry: Arc<Registry>,
    pub engine: Arc<PermissionEngine>,
}

impl PermissionFixture {
    pub async fn create(name: &str) -> Self {
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
        let database = format!(
            "{}_{name}",
            std::env::var("CRISOL_TEST_DATABASE_PREFIX")
                .unwrap_or_else(|_| "crisol_test".to_owned())
        );
        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .unwrap();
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
        let (server, _) = url.rsplit_once('/').unwrap();
        let pool = PgPoolOptions::new()
            .max_connections(4)
            .connect(&format!("{server}/{database}"))
            .await
            .unwrap();
        let modules: Vec<&dyn Module> = vec![&BaseModule, &PartnerReviewModule];
        let registry = Arc::new(
            RegistryBuilder::build(
                &modules,
                &["base".to_owned(), PartnerReviewModule::NAME.to_owned()],
            )
            .unwrap(),
        );
        let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
        ModuleInstaller::install(&mut environment, &modules)
            .await
            .unwrap();
        environment.commit().await.unwrap();
        Self {
            pool,
            registry,
            engine: PermissionEngine::new(),
        }
    }

    /// An environment without policy: the superuser.
    pub async fn superuser(&self) -> Environment {
        Environment::begin(self.registry.clone(), &self.pool)
            .await
            .unwrap()
            .with_companies(vec![1])
            .with_company(1)
    }

    /// An environment of the user with their permission policy.
    pub async fn as_user(&self, user_id: i64) -> Environment {
        let (environment, _) = self.with_policy(user_id).await;
        environment
    }

    pub async fn with_policy(&self, user_id: i64) -> (Environment, Arc<PermissionPolicy>) {
        let mut environment = Environment::begin(self.registry.clone(), &self.pool)
            .await
            .unwrap();
        let user = UserContextLoader::load(&mut environment, user_id)
            .await
            .unwrap();
        let policy = self.engine.policy(&mut environment, &user).await.unwrap();
        let environment = environment
            .with_user(user_id)
            .with_companies(user.company_ids.clone())
            .with_company(user.company_id)
            .with_access_policy(policy.clone());
        (environment, policy)
    }

    /// The id of a record by external identifier (`base.group_user`).
    pub async fn reference(&self, environment: &mut Environment, xml_id: &str) -> i64 {
        let (module, name) = xml_id.split_once('.').unwrap();
        let domain = Domain::condition("module", DomainOperator::Equal, json!(module)).and(
            Domain::condition("name", DomainOperator::Equal, json!(name)),
        );
        let rows = environment
            .search_read("ir.model.data", &domain, &["res_id"], &SearchOptions::new())
            .await
            .unwrap();
        rows[0].get("res_id").and_then(Value::as_integer).unwrap()
    }

    /// A user with the given groups (external identifiers or ids).
    pub async fn user(
        &self,
        environment: &mut Environment,
        login: &str,
        group_ids: Vec<i64>,
    ) -> i64 {
        environment
            .create(
                "res.users",
                vec![
                    FieldValues::new()
                        .with("name", login)
                        .with("login", login)
                        .with("company_id", 1)
                        .with("company_ids", Value::Ids(vec![1]))
                        .with("group_ids", Value::Ids(group_ids)),
                ],
            )
            .await
            .unwrap()
            .ids()[0]
    }

    pub async fn group(&self, environment: &mut Environment, name: &str) -> i64 {
        environment
            .create("res.groups", vec![FieldValues::new().with("name", name)])
            .await
            .unwrap()
            .ids()[0]
    }

    pub async fn grant(&self, environment: &mut Environment, values: FieldValues) -> i64 {
        let values = values.with("name", "test permission");
        environment
            .create("crisol.grant", vec![values])
            .await
            .unwrap()
            .ids()[0]
    }

    pub async fn partners(&self, environment: &mut Environment, cities: &[&str]) -> Vec<i64> {
        let rows = cities
            .iter()
            .map(|city| {
                FieldValues::new()
                    .with("name", format!("Partner {city}"))
                    .with("city", *city)
            })
            .collect();
        environment
            .create("res.partner", rows)
            .await
            .unwrap()
            .ids()
            .to_vec()
    }

    /// Ids of the partners the environment's user can search.
    pub async fn visible_partners(&self, environment: &mut Environment, ids: &[i64]) -> Vec<i64> {
        let domain = Domain::condition("id", DomainOperator::In, json!(ids));
        let mut found = environment
            .search("res.partner", &domain, &SearchOptions::new())
            .await
            .unwrap()
            .ids()
            .to_vec();
        found.sort();
        found
    }
}
