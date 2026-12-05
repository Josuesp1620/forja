mod support;

use std::sync::Arc;

use crisol_core::{
    CrisolError, DomainParser, FieldDefinition, FieldValues, ModelDefinition, ModuleManifest, Value,
};
use crisol_orm::sql::JsonValueReader;
use crisol_orm::{
    AttachmentStore, ContentHash, DiskAttachmentStore, Module, OrmError, RegistryBuilder,
    SearchOptions,
};
use serde_json::json;
use support::TestDatabase;

struct DocumentModule;

impl Module for DocumentModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("document", "1.0.0", "Documents")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(
            ModelDefinition::new("document.file", "Document")
                .field(FieldDefinition::char("name"))
                .field(FieldDefinition::binary("content"))
                .field(FieldDefinition::image("logo").max_bytes(16)),
        );
    }
}

fn store(name: &str) -> Arc<DiskAttachmentStore> {
    let directory = std::env::temp_dir().join(format!("crisol_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    Arc::new(DiskAttachmentStore::new(directory))
}

#[tokio::test]
async fn the_disk_store_is_content_addressed() {
    let store = store("orm2_disk_store");
    let reference = store.store(b"hello").await.unwrap();
    assert_eq!(
        reference,
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );
    assert_eq!(store.store(b"hello").await.unwrap(), reference);
    assert!(store.directory().join("2c").join(&reference).is_file());
    assert_eq!(store.load(&reference).await.unwrap(), b"hello");
    assert!(store.load("../../etc/passwd").await.is_err());
    assert!(ContentHash::is_valid(&reference));
    assert!(!ContentHash::is_valid("2CF24DBA"));
}

#[tokio::test]
async fn binary_fields_keep_a_reference_and_the_content_in_the_store() {
    let database = TestDatabase::create("orm2_binary", &[&DocumentModule], &["document"]).await;
    let store = store("orm2_binary");
    let mut environment = database
        .environment()
        .await
        .with_attachment_store(store.clone());
    let files = environment
        .create(
            "document.file",
            vec![
                FieldValues::new()
                    .with("name", "Contract")
                    .with("content", b"%PDF-1.7 contract".to_vec())
                    .with("logo", b"\x89PNG small".to_vec()),
                FieldValues::new().with("name", "Empty"),
            ],
        )
        .await
        .unwrap();
    let rows = files
        .read(&mut environment, &["content", "logo"])
        .await
        .unwrap();
    let Some(Value::Text(reference)) = rows[0].get("content") else {
        panic!("content holds a reference");
    };
    assert_eq!(reference, &ContentHash::of(b"%PDF-1.7 contract"));
    assert_eq!(store.load(reference).await.unwrap(), b"%PDF-1.7 contract");
    assert_eq!(rows[1].get("content"), Some(&Value::Null));

    let with_content = DomainParser::parse(&json!([["content", "!=", false]])).unwrap();
    let found = environment
        .search("document.file", &with_content, &SearchOptions::new())
        .await
        .unwrap();
    assert_eq!(found.ids(), &files.ids()[..1]);
    let by_value = DomainParser::parse(&json!([["content", "=", "abc"]])).unwrap();
    assert!(
        environment
            .search("document.file", &by_value, &SearchOptions::new())
            .await
            .is_err()
    );

    let copy = environment
        .create(
            "document.file",
            vec![
                FieldValues::new()
                    .with("name", "Copy")
                    .with("content", reference.as_str()),
            ],
        )
        .await
        .unwrap();
    let row = &copy.read(&mut environment, &["content"]).await.unwrap()[0];
    assert_eq!(row.get("content"), Some(&Value::Text(reference.clone())));
}

#[tokio::test]
async fn images_respect_their_size_limit() {
    let database = TestDatabase::create("orm2_image_size", &[&DocumentModule], &["document"]).await;
    let mut environment = database
        .environment()
        .await
        .with_attachment_store(store("orm2_image_size"));
    let error = environment
        .create(
            "document.file",
            vec![FieldValues::new().with("logo", vec![0u8; 17])],
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        OrmError::Core(CrisolError::Validation(message)) if message.contains("up to 16 bytes")
    ));
}

#[tokio::test]
async fn without_a_store_binary_writes_fail() {
    let database =
        TestDatabase::create("orm2_binary_no_store", &[&DocumentModule], &["document"]).await;
    let mut environment = database.environment().await;
    let error = environment
        .create(
            "document.file",
            vec![FieldValues::new().with("content", b"x".to_vec())],
        )
        .await
        .unwrap_err();
    assert!(matches!(error, OrmError::Attachment(_)));
}

#[test]
fn api_json_takes_base64_or_a_reference() {
    let kind = crisol_core::FieldKind::Binary;
    assert_eq!(
        JsonValueReader::read(&kind, &json!("aGVsbG8=")).unwrap(),
        Value::Bytes(b"hello".to_vec())
    );
    let reference = ContentHash::of(b"hello");
    assert_eq!(
        JsonValueReader::read(&kind, &json!(reference)).unwrap(),
        Value::Text(reference)
    );
    assert_eq!(Value::Bytes(b"hello".to_vec()).to_json(), json!("aGVsbG8="));
}
