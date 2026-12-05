use std::sync::Arc;

use forja_core::{FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value};
use forja_loader::{
    ExternalIdentifier, ExternalIdentifierStore, LanguageInstaller, ModuleInstaller,
    TranslationCatalog, TranslationOverwrite,
};
use forja_module_base::BaseModule;
use forja_orm::{Environment, Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Executor, Row};

/// Countries with names translated by `.po` files, one of them `noupdate`;
/// installing the module turns Spanish (Peru) on.
struct CountryPoModule;

impl CountryPoModule {
    fn po(language: &str, entries: &[(&str, &str, &str)]) -> String {
        let mut content = format!(
            "msgid \"\"\nmsgstr \"\"\n\"Language: {language}\\n\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n"
        );
        for (xml_id, source, translation) in entries {
            content.push_str(&format!(
                "\n#. module: country_po\n#: model:test.country,name:{xml_id}\nmsgid \"{source}\"\nmsgstr \"{translation}\"\n"
            ));
        }
        content
    }
}

impl Module for CountryPoModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("country_po", "1.0.0", "Countries").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("test.country", "Country")
                .field(FieldDefinition::char("name").translate().required())
                .field(FieldDefinition::char("code")),
        );
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![ModuleDataFile::new(
            "data/countries.xml",
            r#"<forja>
    <record id="base.lang_es_PE" model="res.lang">
        <field name="active">True</field>
    </record>
    <record id="pe" model="test.country">
        <field name="name">Peru</field>
        <field name="code">PE</field>
    </record>
    <data noupdate="1">
        <record id="cl" model="test.country">
            <field name="name">Chile</field>
            <field name="code">CL</field>
        </record>
    </data>
</forja>"#,
        )]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new(
                "i18n/es.po",
                &Self::po(
                    "es",
                    &[
                        ("country_po.pe", "Peru", "Perú"),
                        ("country_po.cl", "Chile", "Chile (es)"),
                        ("country_po.unknown", "Nowhere", "Ninguna parte"),
                    ],
                ),
            ),
            ModuleTranslationFile::new(
                "i18n/es_419.po",
                &Self::po("es_419", &[("country_po.pe", "Peru", "Perú (latino)")]),
            ),
            ModuleTranslationFile::new(
                "i18n_extra/es_PE.po",
                &Self::po("es_PE", &[("country_po.cl", "Chile", "Chile (Perú)")]),
            ),
        ]
    }
}

async fn fresh_pool(name: &str) -> PgPool {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let database = format!(
        "{}_{name}",
        std::env::var("FORJA_TEST_DATABASE_PREFIX").unwrap_or_else(|_| "forja_test".to_owned())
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

async fn record_id(environment: &mut Environment, xml_id: &str) -> i64 {
    let identifier = ExternalIdentifier::parse(xml_id, "").unwrap();
    ExternalIdentifierStore::record_id(environment, &identifier)
        .await
        .unwrap()
}

async fn name(environment: &mut Environment, id: i64, language: &str) -> Value {
    environment.set_language(language);
    let rows = environment
        .browse("test.country", vec![id])
        .read(environment, &["name"])
        .await
        .unwrap();
    environment.set_language("en_US");
    rows[0].get("name").cloned().unwrap()
}

#[tokio::test]
async fn module_terms_follow_the_chain_noupdate_and_language_activation() {
    let pool = fresh_pool("loader_translation_import").await;
    let modules: Vec<&dyn Module> = vec![&BaseModule, &CountryPoModule];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["country_po".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    let peru = record_id(&mut environment, "country_po.pe").await;
    let chile = record_id(&mut environment, "country_po.cl").await;
    assert_eq!(
        name(&mut environment, peru, "es_PE").await,
        Value::from("Perú (latino)")
    );
    assert_eq!(
        name(&mut environment, chile, "es_PE").await,
        Value::from("Chile (Perú)")
    );
    environment.commit().await.unwrap();
    let stored: serde_json::Value = sqlx::query("SELECT name FROM test_country WHERE id = $1")
        .bind(peru)
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert_eq!(
        stored,
        serde_json::json!({"en_US": "Peru", "es_PE": "Perú (latino)"}),
        "translations are stored under the full code of active languages only"
    );

    let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
    environment.set_language("es_PE");
    for (id, text) in [(peru, "Mi Perú"), (chile, "Mi Chile")] {
        environment
            .browse("test.country", vec![id])
            .write(&mut environment, FieldValues::new().with("name", text))
            .await
            .unwrap();
    }
    environment.set_language("en_US");
    ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    assert_eq!(
        name(&mut environment, peru, "es_PE").await,
        Value::from("Perú (latino)"),
        "updates overwrite translations of updatable records"
    );
    assert_eq!(
        name(&mut environment, chile, "es_PE").await,
        Value::from("Mi Chile"),
        "noupdate records keep their translations"
    );

    let catalog = TranslationCatalog::from_modules(&modules).unwrap();
    LanguageInstaller::install(
        &mut environment,
        &catalog,
        &["es_MX".to_owned()],
        TranslationOverwrite::UpdatableRecords,
    )
    .await
    .unwrap();
    assert!(
        LanguageInstaller::active_codes(&mut environment)
            .await
            .unwrap()
            .contains(&"es_MX".to_owned())
    );
    assert_eq!(
        name(&mut environment, peru, "es_MX").await,
        Value::from("Perú (latino)")
    );
    assert_eq!(
        name(&mut environment, chile, "es_MX").await,
        Value::from("Chile (es)")
    );

    LanguageInstaller::install(
        &mut environment,
        &catalog,
        &["es_PE".to_owned()],
        TranslationOverwrite::Everything,
    )
    .await
    .unwrap();
    assert_eq!(
        name(&mut environment, chile, "es_PE").await,
        Value::from("Chile (Perú)"),
        "a forced overwrite reaches noupdate records"
    );
    let error = LanguageInstaller::install(
        &mut environment,
        &catalog,
        &["xx_XX".to_owned()],
        TranslationOverwrite::UpdatableRecords,
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("xx_XX"), "{error}");
}
