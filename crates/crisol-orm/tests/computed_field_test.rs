mod support;

use std::sync::Arc;

use crisol_core::{
    CrisolError, Domain, DomainOperator, FieldComputer, FieldDefinition, FieldInverse, FieldValues,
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

impl FieldInverse for ContactKind {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let is_company = values.get("kind").and_then(Value::as_text) == Some("company");
        Ok(FieldValues::new().with("is_company", is_company))
    }
}

/// `nickname`: the name in lower case, unless someone wrote another one.
struct Nickname;

impl FieldComputer for Nickname {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(record
            .get("name")
            .and_then(Value::as_text)
            .map_or(Value::Null, |name| Value::from(name.to_lowercase())))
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
                    .computed(&["is_company"], Arc::new(ContactKind))
                    .inverse(Arc::new(ContactKind)),
                )
                .field(
                    FieldDefinition::char("nickname")
                        .computed(&["name"], Arc::new(Nickname))
                        .store()
                        .writable(),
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

#[tokio::test]
async fn computed_fields_with_an_inverse_write_the_fields_they_come_from() {
    let database = database("orm2_computed_inverse").await;
    let mut environment = database.environment().await;
    let contacts = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new()
                    .with("name", "Acme")
                    .with("kind", "company"),
            ],
        )
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["is_company", "kind"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("is_company"), Some(&Value::Boolean(true)));
    assert_eq!(rows[0].get("kind"), Some(&Value::from("company")));

    contacts
        .write(&mut environment, FieldValues::new().with("kind", "person"))
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["is_company"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("is_company"), Some(&Value::Boolean(false)));
    assert!(
        contacts
            .write(&mut environment, FieldValues::new().with("kind", "robot"))
            .await
            .is_err(),
        "the options of the computed field are checked"
    );

    let members = environment
        .create(
            "x.member",
            vec![FieldValues::new().with("name", "Bob").with("login", "bob")],
        )
        .await
        .unwrap();
    members
        .write(&mut environment, FieldValues::new().with("kind", "company"))
        .await
        .unwrap();
    let rows = members
        .read(&mut environment, &["is_company", "kind"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("is_company"), Some(&Value::Boolean(true)));
    assert_eq!(rows[0].get("kind"), Some(&Value::from("company")));
}

#[tokio::test]
async fn writable_stored_computed_fields_keep_written_values_until_a_dependency_changes() {
    let database = database("orm2_computed_writable").await;
    let mut environment = database.environment().await;
    let contacts = environment
        .create(
            "x.contact",
            vec![
                FieldValues::new().with("name", "Ann"),
                FieldValues::new()
                    .with("name", "Bob")
                    .with("nickname", "bobby"),
            ],
        )
        .await
        .unwrap();
    let nicknames = |rows: Vec<FieldValues>| -> Vec<Value> {
        rows.iter()
            .map(|row| row.get("nickname").cloned().unwrap_or(Value::Null))
            .collect()
    };
    let rows = contacts
        .read(&mut environment, &["nickname"])
        .await
        .unwrap();
    assert_eq!(nicknames(rows), [Value::from("ann"), Value::from("bobby")]);

    contacts
        .write(&mut environment, FieldValues::new().with("nickname", "pal"))
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["nickname"])
        .await
        .unwrap();
    assert_eq!(nicknames(rows), [Value::from("pal"), Value::from("pal")]);

    contacts
        .write(
            &mut environment,
            FieldValues::new()
                .with("name", "Cy")
                .with("nickname", "cee"),
        )
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["nickname"])
        .await
        .unwrap();
    assert_eq!(nicknames(rows), [Value::from("cee"), Value::from("cee")]);

    contacts
        .write(&mut environment, FieldValues::new().with("name", "Dee"))
        .await
        .unwrap();
    let rows = contacts
        .read(&mut environment, &["nickname"])
        .await
        .unwrap();
    assert_eq!(nicknames(rows), [Value::from("dee"), Value::from("dee")]);
}
