mod support;

use chrono::{Duration, Utc};
use crisol_core::{Domain, DomainOperator, Value};
use crisol_orm::SearchOptions;
use crisol_security::{ApiKeyAuthenticator, UserContextLoader};
use serde_json::json;
use support::BaseDatabase;

#[tokio::test]
async fn api_keys_are_shown_once_and_log_their_user_in() {
    let database = BaseDatabase::create("base_api_keys").await;
    let mut environment = database.environment().await;
    let admin = environment
        .search(
            "res.users",
            &Domain::condition("login", DomainOperator::Equal, json!("admin")),
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .ids()[0];
    let key = ApiKeyAuthenticator::generate(&mut environment, admin, "Reports", None, None)
        .await
        .unwrap();
    let user = ApiKeyAuthenticator::resolve(&mut environment, &key)
        .await
        .unwrap();
    assert_eq!(user.user_id, admin);
    let stored = environment
        .search_read(
            "res.users.apikeys",
            &Domain::all(),
            &["name", "key", "index"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(stored[0].get("name"), Some(&Value::from("Reports")));
    assert_ne!(
        stored[0].get("key"),
        Some(&Value::from(key.as_str())),
        "only the hash is stored"
    );
    assert!(
        ApiKeyAuthenticator::resolve(&mut environment, &format!("{key}x"))
            .await
            .is_err()
    );

    let expired = ApiKeyAuthenticator::generate(
        &mut environment,
        admin,
        "Old",
        None,
        Some(Utc::now() - Duration::minutes(1)),
    )
    .await
    .unwrap();
    assert!(
        ApiKeyAuthenticator::resolve(&mut environment, &expired)
            .await
            .is_err()
    );
    let scoped = ApiKeyAuthenticator::generate(&mut environment, admin, "Mail", Some("mail"), None)
        .await
        .unwrap();
    assert!(
        ApiKeyAuthenticator::resolve(&mut environment, &scoped)
            .await
            .is_err(),
        "a key scoped to something else does not open the API"
    );

    let mut as_admin = database
        .environment()
        .await
        .with_user(admin)
        .with_companies(
            UserContextLoader::load(&mut environment, admin)
                .await
                .unwrap()
                .company_ids,
        );
    let generated = as_admin
        .browse("res.users.apikeys", Vec::new())
        .call(&mut as_admin, "generate", json!({ "name": "Script" }))
        .await
        .unwrap();
    assert_eq!(generated["key"].as_str().map(str::len), Some(64));
    let invalid = as_admin
        .browse("res.users.apikeys", Vec::new())
        .call(&mut as_admin, "generate", json!({ "name": " " }))
        .await;
    assert!(invalid.is_err(), "a key needs a description");
}
