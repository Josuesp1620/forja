use std::sync::Arc;

use crisol_core::{FieldDefinition, ModelDefinition, ModuleManifest, OnDelete, Value};
use crisol_loader::{ExternalIdentifier, ExternalIdentifierStore, ModuleInstaller};
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, Module, ModuleDataFile, RegistryBuilder};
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

/// A module whose data file changes between two versions.
struct CatalogModule {
    data: &'static str,
}

impl Module for CatalogModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("catalog", "1.0.0", "Catalog").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry
            .model(ModelDefinition::new("catalog.tag", "Tag").field(FieldDefinition::char("name")));
        registry.model(
            ModelDefinition::new("catalog.item", "Item")
                .field(FieldDefinition::char("name"))
                .field(
                    FieldDefinition::many2one("tag_id", "catalog.tag")
                        .on_delete(OnDelete::Restrict),
                ),
        );
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![ModuleDataFile::new("data/catalog.xml", self.data)]
    }
}

async fn install(pool: &PgPool, module: &CatalogModule) -> crisol_loader::InstallReport {
    let modules: Vec<&dyn Module> = vec![&BaseModule, module];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["catalog".to_owned()]).unwrap());
    let mut environment = Environment::begin(registry, pool).await.unwrap();
    let report = ModuleInstaller::install(&mut environment, &modules)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    report
}

async fn environment(pool: &PgPool, module: &CatalogModule) -> Environment {
    let modules: Vec<&dyn Module> = vec![&BaseModule, module];
    let registry = Arc::new(RegistryBuilder::build(&modules, &["catalog".to_owned()]).unwrap());
    Environment::begin(registry, pool).await.unwrap()
}

async fn record_of(environment: &mut Environment, xml_id: &str) -> Option<i64> {
    let identifier = ExternalIdentifier::parse(xml_id, "catalog").unwrap();
    ExternalIdentifierStore::lookup(environment, &identifier)
        .await
        .unwrap()
        .map(|(_, record_id, _)| record_id)
}

#[tokio::test]
async fn an_empty_many2one_in_a_data_file_clears_the_link() {
    let pool = fresh_pool("loader_empty_many2one").await;
    let first = CatalogModule {
        data: r#"<crisol>
            <record id="menu_root" model="ir.ui.menu"><field name="name">Catalog</field></record>
            <record id="menu_items" model="ir.ui.menu">
                <field name="name">Items</field>
                <field name="parent_id" ref="menu_root"/>
            </record>
        </crisol>"#,
    };
    install(&pool, &first).await;
    let second = CatalogModule {
        data: r#"<crisol>
            <record id="menu_root" model="ir.ui.menu"><field name="name">Catalog</field></record>
            <record id="menu_items" model="ir.ui.menu">
                <field name="name">Items</field>
                <field name="parent_id"/>
            </record>
        </crisol>"#,
    };
    install(&pool, &second).await;
    let mut environment = environment(&pool, &second).await;
    let items = record_of(&mut environment, "menu_items").await.unwrap();
    let rows = environment
        .browse("ir.ui.menu", vec![items])
        .read(&mut environment, &["parent_id"])
        .await
        .unwrap();
    assert_eq!(rows[0].get("parent_id"), Some(&Value::Null));
}
