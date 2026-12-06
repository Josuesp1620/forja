mod support;

use std::sync::Arc;

use crisol_core::{
    CrisolError, Domain, DomainOperator, FieldComputer, FieldDefinition, FieldValues,
    ModelDefinition, ModuleManifest, Value,
};
use crisol_orm::{Module, RegistryBuilder, SearchOptions};
use support::TestDatabase;

/// `kind`: `company` for companies, `person` otherwise (Odoo's `company_type`).
struct ContactKind;

impl FieldComputer for ContactKind {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let is_company = matches!(record.get("is_company"), Some(Value::Boolean(true)));
        Ok(Value::from(if is_company { "company" } else { "person" }))
    }
}

/// `label`: the name followed by the kind, computed from another computed field.
struct ContactLabel;

impl FieldComputer for ContactLabel {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let text = |field: &str| record.get(field).and_then(Value::as_text).unwrap_or("");
        Ok(Value::from(format!("{} ({})", text("name"), text("kind"))))
    }
}

struct ContactModule;

impl Module for ContactModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("contacts", "1.0.0", "Computed contacts")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("x.contact", "Contact")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::boolean("is_company").default(false))
                .field(
                    FieldDefinition::selection(
                        "kind",
                        &[("person", "Person"), ("company", "Company")],
                    )
                    .computed(&["is_company"], Arc::new(ContactKind)),
                )
                .field(
                    FieldDefinition::char("label")
                        .computed(&["name", "kind"], Arc::new(ContactLabel)),
                ),
        );
        registry.model(
            ModelDefinition::new("x.member", "Member")
                .inherits("x.contact", "contact_id")
                .field(FieldDefinition::char("login")),
        );
    }
}

async fn database(name: &str) -> TestDatabase {
    TestDatabase::create(name, &[&ContactModule], &["contacts"]).await
}

#[tokio::test]
async fn computed_fields_without_store_have_no_column_and_compute_on_read() {
    let database = database("orm2_computed_on_read").await;
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns WHERE table_name = 'x_contact'",
    )
    .fetch_all(&database.pool)
    .await
    .unwrap();
    assert!(
        !columns
            .iter()
            .any(|column| column == "kind" || column == "label")
    );

    let mut environment = database.environment().await;
    let contacts = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new()
                    .with("name", "Acme")
                    .with("is_company", true),
                FieldValues::new().with("name", "Ann"),
            ],
        )
        .await
        .unwrap();
    let before = environment.query_count();
    let rows = contacts.read(&mut environment, &["label"]).await.unwrap();
    assert_eq!(
        environment.query_count() - before,
        1,
        "one read of the dependencies, computed ones included"
    );
    assert_eq!(rows[0].get("label"), Some(&Value::from("Acme (company)")));
    assert_eq!(rows[1].get("label"), Some(&Value::from("Ann (person)")));

    contacts
        .write(
            &mut environment,
            FieldValues::new().with("is_company", true),
        )
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["kind", "name"])
        .await
        .unwrap();
    assert_eq!(rows[1].get("kind"), Some(&Value::from("company")));
}

#[tokio::test]
async fn computed_fields_without_store_are_read_through_delegation() {
    let database = database("orm2_computed_delegated").await;
    let mut environment = database.environment().await;
    let members = environment
        .create(
            "x.member",
            vec![FieldValues::new().with("name", "Bob").with("login", "bob")],
        )
        .await
        .unwrap();
    let rows = members
        .read(&mut environment, &["kind", "label"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("kind"), Some(&Value::from("person")));
    assert_eq!(rows[0].get("label"), Some(&Value::from("Bob (person)")));
}

#[tokio::test]
async fn computed_fields_without_store_refuse_writes_searches_and_ordering() {
    let database = database("orm2_computed_refusals").await;
    let mut environment = database.environment().await;
    let contacts = environment
        .create("x.contact", vec![FieldValues::new().with("name", "Acme")])
        .await
        .unwrap();
    assert!(
        contacts
            .write(&mut environment, FieldValues::new().with("label", "x"))
            .await
            .is_err()
    );
    let domain = Domain::condition("kind", DomainOperator::Equal, "person".into());
    assert!(
        environment
            .search("x.contact", &domain, &SearchOptions::default())
            .await
            .is_err()
    );
    let ordered = SearchOptions {
        order: Some("label".to_owned()),
        ..SearchOptions::default()
    };
    assert!(
        environment
            .search("x.contact", &Domain::all(), &ordered)
            .await
            .is_err()
    );
}
