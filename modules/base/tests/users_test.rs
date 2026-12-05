mod support;

use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::SearchOptions;
use crisol_security::Authenticator;
use serde_json::json;
use support::BaseDatabase;

#[tokio::test]
async fn users_are_contacts_and_their_logins_are_logged() {
    let database = BaseDatabase::create("base_users").await;
    let mut environment = database.environment().await;
    let company = environment
        .search(
            "res.company",
            &Domain::all(),
            &SearchOptions::new().limit(1),
        )
        .await
        .unwrap()
        .ids()[0];
    let users = environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", "Ana Ruiz")
                    .with("login", "ana")
                    .with("email", "ana@example.com")
                    .with("lang", "es_PE")
                    .with("tz", "America/Lima")
                    .with("company_id", company),
            ],
        )
        .await
        .unwrap();
    let user = &users
        .read(&mut environment, &["partner_id", "name", "lang"])
        .await
        .unwrap()[0];
    let partner_id = user.get("partner_id").and_then(Value::as_integer).unwrap();
    let partner = &environment
        .browse("res.partner", vec![partner_id])
        .read(
            &mut environment,
            &["name", "email", "lang", "tz", "user_ids"],
        )
        .await
        .unwrap()[0];
    assert_eq!(partner.get("name"), Some(&Value::from("Ana Ruiz")));
    assert_eq!(partner.get("email"), Some(&Value::from("ana@example.com")));
    assert_eq!(partner.get("lang"), Some(&Value::from("es_PE")));
    assert_eq!(partner.get("tz"), Some(&Value::from("America/Lima")));
    assert_eq!(
        partner.get("user_ids"),
        Some(&Value::Ids(users.ids().to_vec()))
    );

    users
        .write(&mut environment, FieldValues::new().with("lang", "en_US"))
        .await
        .unwrap();
    let partner = &environment
        .browse("res.partner", vec![partner_id])
        .read(&mut environment, &["lang"])
        .await
        .unwrap()[0];
    assert_eq!(
        partner.get("lang"),
        Some(&Value::from("en_US")),
        "preferences are written on the contact"
    );

    Authenticator::set_password(&mut environment, "ana", "secret-password")
        .await
        .unwrap();
    Authenticator::login(&mut environment, "ana", "secret-password")
        .await
        .unwrap();
    let logs = environment
        .search_read(
            "res.users.log",
            &Domain::condition("create_uid", DomainOperator::Equal, json!(users.ids()[0])),
            &["create_date"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(logs.len(), 1, "one log entry per login");
    let user = &users.read(&mut environment, &["login_date"]).await.unwrap()[0];
    assert_eq!(user.get("login_date"), logs[0].get("create_date"));
}
