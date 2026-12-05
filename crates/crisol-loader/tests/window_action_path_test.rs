use std::collections::HashSet;
use std::sync::Arc;

use crisol_core::{CrisolError, Domain, FieldValues, Value};
use crisol_loader::ModuleInstaller;
use crisol_module_base::BaseModule;
use crisol_module_base::models::WindowAction;
use crisol_module_l10n_pe::PeruLocalizationModule;
use crisol_orm::{Environment, Module, OrmError, RegistryBuilder, SearchOptions};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Executor};

async fn fresh_pool(name: &str) -> PgPool {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let database = format!(
        "{}_{name}",
        std::env::var("CRISOL_TEST_DATABASE_PREFIX").unwrap_or_else(|_| "crisol_test".to_owned())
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
    PgPoolOptions::new()
        .max_connections(2)
        .connect(&format!("{server}/{database}"))
        .await
        .unwrap()
}

/// Every shipped module installed, in one transaction.
async fn installed_environment(name: &str) -> Environment {
    let pool = fresh_pool(name).await;
    let modules: Vec<&dyn Module> = vec![&BaseModule, &PeruLocalizationModule];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["l10n_pe".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, &pool).await.unwrap();
    ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    environment
}

fn action(path: Option<&str>) -> FieldValues {
    let values = FieldValues::new()
        .with("name", "Partners")
        .with("res_model", "res.partner");
    match path {
        Some(path) => values.with("path", path),
        None => values,
    }
}

fn validation_message(error: OrmError) -> String {
    match error {
        OrmError::Core(CrisolError::Validation(message)) => message,
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[tokio::test]
async fn every_shipped_action_has_a_valid_unique_path() {
    let mut environment = installed_environment("action_paths_shipped").await;
    let actions = environment
        .search_read(
            "ir.actions.act_window",
            &Domain::all(),
            &["name", "path"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert!(!actions.is_empty());
    let mut paths = HashSet::new();
    for action in &actions {
        let path = action
            .get("path")
            .and_then(Value::as_text)
            .unwrap_or_else(|| panic!("{action:?} has no path"));
        assert!(
            !path.starts_with("action-") && !path.starts_with("m-") && path != "new",
            "{path}"
        );
        assert!(paths.insert(path.to_owned()), "`{path}` is repeated");
    }
    for expected in ["contacts", "companies", "users", "sequences", "apps"] {
        assert!(paths.contains(expected), "{expected}");
    }
}

#[tokio::test]
async fn paths_follow_odoo_rules() {
    let mut environment = installed_environment("action_paths_rules").await;
    let accepted = environment
        .create(
            "ir.actions.act_window",
            vec![action(Some("partner-cards_2"))],
        )
        .await;
    assert!(accepted.is_ok(), "{accepted:?}");
    let rejected = [
        ("Partners", WindowAction::INVALID_PATH),
        ("2partners", WindowAction::INVALID_PATH),
        ("partners.all", WindowAction::INVALID_PATH),
        ("m-partners", WindowAction::RESERVED_MODEL_PREFIX),
        ("action-partners", WindowAction::RESERVED_ACTION_PREFIX),
        ("new", WindowAction::RESERVED_NEW),
    ];
    for (path, term) in rejected {
        let error = environment
            .create("ir.actions.act_window", vec![action(Some(path))])
            .await
            .unwrap_err();
        assert_eq!(validation_message(error), term.source, "{path}");
    }
    let missing = environment
        .create("ir.actions.act_window", vec![action(None)])
        .await
        .unwrap_err();
    assert!(validation_message(missing).contains("path"));
    let duplicate = environment
        .create("ir.actions.act_window", vec![action(Some("contacts"))])
        .await
        .unwrap_err();
    assert!(
        matches!(duplicate, OrmError::Database(_)),
        "the unique index refuses a second `contacts`: {duplicate:?}"
    );
}
