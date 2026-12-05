mod support;

use forja_core::{
    DomainParser, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value,
};
use forja_orm::sql::TranslatedText;
use forja_orm::{Environment, Module, RegistryBuilder, SearchOptions};
use serde_json::json;
use support::TestDatabase;

struct CountryModule;

impl Module for CountryModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("country", "1.0.0", "Countries")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("res.country", "Country")
                .order("name")
                .field(FieldDefinition::char("name").translate().required())
                .field(FieldDefinition::char("code"))
                .field(FieldDefinition::html("note").translate()),
        );
    }
}

async fn names(environment: &mut Environment, domain: serde_json::Value) -> Vec<String> {
    let domain = DomainParser::parse(&domain).unwrap();
    environment
        .search_read("res.country", &domain, &["name"], &SearchOptions::new())
        .await
        .unwrap()
        .iter()
        .map(|row| row.get("name").unwrap().as_text().unwrap().to_owned())
        .collect()
}

#[test]
fn the_fallback_chain_goes_to_the_base_language_then_english() {
    assert_eq!(
        TranslatedText::fallback_chain("es_PE"),
        ["es_PE", "es", "en_US"]
    );
    assert_eq!(TranslatedText::fallback_chain("en_US"), ["en_US", "en"]);
    assert_eq!(TranslatedText::fallback_chain("fr"), ["fr", "en_US"]);
    assert_eq!(
        TranslatedText::pick(Some(json!({"es": "Alemania", "en_US": "Germany"})), "es_PE"),
        Value::from("Alemania")
    );
    assert_eq!(
        TranslatedText::pick(Some(json!({"de_DE": "Deutschland"})), "es_PE"),
        Value::from("Deutschland"),
        "the first stored value is the last resort"
    );
}

#[tokio::test]
async fn translatable_fields_read_write_search_and_order_by_language() {
    let database = TestDatabase::create("orm2_translations", &[&CountryModule], &["country"]).await;
    let mut environment = database.environment().await;
    let countries = environment
        .create(
            "res.country",
            vec![
                FieldValues::new()
                    .with("name", "Germany")
                    .with("code", "DE"),
                FieldValues::new().with("name", "Peru").with("code", "PE"),
                FieldValues::new().with("name", "Spain").with("code", "ES"),
            ],
        )
        .await
        .unwrap();
    let ids = countries.ids().to_vec();
    environment.commit().await.unwrap();

    let mut spanish = database.environment().await.with_language("es_PE");
    spanish
        .browse("res.country", vec![ids[0]])
        .write(&mut spanish, FieldValues::new().with("name", "Alemania"))
        .await
        .unwrap();
    spanish.set_language("es");
    spanish
        .browse("res.country", vec![ids[1]])
        .write(&mut spanish, FieldValues::new().with("name", "Perú"))
        .await
        .unwrap();
    spanish.set_language("es_PE");
    spanish
        .browse("res.country", vec![ids[2]])
        .write(
            &mut spanish,
            FieldValues::new()
                .with("name", "España")
                .with("note", "<b>Hola</b><script>x</script>"),
        )
        .await
        .unwrap();

    assert_eq!(
        names(&mut spanish, json!([])).await,
        ["Alemania", "España", "Perú"],
        "ordered by the Spanish names, Perú read through `es`"
    );
    assert_eq!(
        names(&mut spanish, json!([["name", "ilike", "alem"]])).await,
        ["Alemania"]
    );
    assert_eq!(
        names(&mut spanish, json!([["name", "=", "Perú"]])).await,
        ["Perú"]
    );
    assert!(
        names(&mut spanish, json!([["name", "=", "Germany"]]))
            .await
            .is_empty()
    );
    let note = &spanish
        .browse("res.country", vec![ids[2]])
        .read(&mut spanish, &["note"])
        .await
        .unwrap()[0];
    assert_eq!(note.get("note"), Some(&Value::from("<b>Hola</b>")));
    spanish.commit().await.unwrap();

    let mut english = database.environment().await;
    assert_eq!(
        names(&mut english, json!([])).await,
        ["Germany", "Peru", "Spain"],
        "English values are untouched"
    );
    assert_eq!(
        names(&mut english, json!([["name", "ilike", "alem"]]))
            .await
            .len(),
        0
    );
    let groups = english
        .read_group("res.country", &forja_core::Domain::all(), "name", &[])
        .await
        .unwrap();
    assert_eq!(groups[0].value, Value::from("Germany"));

    let mut french = database.environment().await.with_language("fr_FR");
    assert_eq!(
        names(&mut french, json!([])).await,
        ["Germany", "Peru", "Spain"],
        "missing languages fall back to English"
    );

    let mut created_in_spanish = database.environment().await.with_language("es_PE");
    let chile = created_in_spanish
        .create(
            "res.country",
            vec![FieldValues::new().with("name", "Chile")],
        )
        .await
        .unwrap();
    created_in_spanish.commit().await.unwrap();
    let mut english = database.environment().await;
    let row = &chile.read(&mut english, &["name"]).await.unwrap()[0];
    assert_eq!(
        row.get("name"),
        Some(&Value::from("Chile")),
        "creating fills en_US"
    );
}

#[tokio::test]
async fn only_text_fields_can_be_translated() {
    struct BrokenModule;
    impl Module for BrokenModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("broken", "1.0.0", "Broken")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("broken.item", "Broken")
                    .field(FieldDefinition::integer("count").translate()),
            );
        }
    }
    let error = RegistryBuilder::build(&[&BrokenModule], &["broken".to_owned()])
        .err()
        .unwrap();
    assert!(error.to_string().contains("can be translated"));
}

#[tokio::test]
async fn a_field_that_becomes_translatable_keeps_its_text_as_english() {
    struct PlainModule;
    impl Module for PlainModule {
        fn manifest(&self) -> ModuleManifest {
            ModuleManifest::new("plain", "1.0.0", "Plain")
        }
        fn register(&self, registry: &mut RegistryBuilder) {
            registry.model(
                ModelDefinition::new("res.country", "Country")
                    .field(FieldDefinition::char("name").required()),
            );
        }
    }
    let database =
        TestDatabase::create("orm2_translatable_column", &[&PlainModule], &["plain"]).await;
    let mut environment = database.environment().await;
    let peru = environment
        .create("res.country", vec![FieldValues::new().with("name", "Peru")])
        .await
        .unwrap();
    environment.commit().await.unwrap();

    let registry = std::sync::Arc::new(
        RegistryBuilder::build(&[&CountryModule], &["country".to_owned()]).unwrap(),
    );
    let mut environment = Environment::begin(registry.clone(), &database.pool)
        .await
        .unwrap();
    let report = forja_orm::SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert_eq!(report.columns_translated, ["res_country.name"]);
    let again = forja_orm::SchemaSynchronizer::synchronize(&mut environment)
        .await
        .unwrap();
    assert!(again.columns_translated.is_empty());
    environment.set_language("es_PE");
    let row = &environment
        .browse("res.country", peru.ids().to_vec())
        .read(&mut environment, &["name"])
        .await
        .unwrap()[0];
    assert_eq!(row.get("name"), Some(&Value::from("Peru")));
}
