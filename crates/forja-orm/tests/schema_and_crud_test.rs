mod support;

use forja_core::{Domain, FieldValues, Value};
use forja_orm::{SchemaSynchronizer, SearchOptions};
use support::{SalesModule, TestDatabase};

#[tokio::test]
async fn schema_synchronization_is_idempotent() {
    let database = TestDatabase::create("schema", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let report = SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert!(report.is_unchanged(), "second run changed: {report:?}");
}

#[tokio::test]
async fn create_read_write_unlink() {
    let database = TestDatabase::create("crud", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let partners = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new().with("name", "Acme").with("city", "Lima"),
                FieldValues::new().with("name", "Beta"),
            ],
        )
        .await
        .unwrap();
    assert_eq!(partners.len(), 2);
    let rows = partners
        .read(&mut environment, &["name", "city", "active"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("city"), Some(&Value::from("Lima")));
    assert_eq!(rows[1].get("city"), Some(&Value::Null));
    assert_eq!(
        rows[1].get("active"),
        Some(&Value::Boolean(true)),
        "default applied"
    );

    partners
        .write(&mut environment, FieldValues::new().with("city", "Cusco"))
        .await
        .unwrap();
    let in_cusco = environment
        .search_count(
            "res.partner",
            &Domain::condition("city", forja_core::DomainOperator::Equal, "Cusco".into()),
        )
        .await
        .unwrap();
    assert_eq!(in_cusco, 2);

    partners.unlink(&mut environment).await.unwrap();
    let left = environment
        .search("res.partner", &Domain::all(), &SearchOptions::new())
        .await
        .unwrap();
    assert!(left.is_empty());
}

#[tokio::test]
async fn validation_rejects_missing_required_and_bad_selection() {
    let database = TestDatabase::create("validation", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    assert!(
        environment
            .create("res.partner", vec![FieldValues::new().with("city", "Lima")])
            .await
            .is_err()
    );
    let partner = environment
        .create("res.partner", vec![FieldValues::new().with("name", "Acme")])
        .await
        .unwrap();
    let bad_state = FieldValues::new()
        .with("name", "SO1")
        .with("partner_id", partner.ids()[0])
        .with("state", "shipped");
    assert!(
        environment
            .create("sale.order", vec![bad_state])
            .await
            .is_err()
    );
    let computed = FieldValues::new().with("amount_total", rust_decimal::Decimal::TEN);
    assert!(
        environment
            .browse("sale.order", vec![1])
            .write(&mut environment, computed)
            .await
            .is_err()
    );
}
