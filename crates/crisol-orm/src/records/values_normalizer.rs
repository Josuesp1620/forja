use std::collections::HashMap;

use crisol_core::{CrisolError, FieldDefinition, FieldKind, FieldValues, Value};

use super::HtmlSanitizer;
use crate::{
    AttachmentStore, ContentHash, Environment, MimeSniffer, ModelSchema, OrmError, StoredContent,
};

/// Rewrites written values into their stored form before they reach SQL:
/// HTML is sanitized and binary content goes to the attachment store, leaving
/// its reference and remembering what `ir.attachment` keeps about it. One
/// normalizer serves every row of a create or write.
pub struct ValuesNormalizer {
    sanitizer: HtmlSanitizer,
    contents: HashMap<String, StoredContent>,
}

impl ValuesNormalizer {
    pub fn new() -> Self {
        Self {
            sanitizer: HtmlSanitizer::new(),
            contents: HashMap::new(),
        }
    }

    pub async fn normalize(
        &mut self,
        environment: &mut Environment,
        schema: &ModelSchema,
        values: &mut FieldValues,
    ) -> Result<(), OrmError> {
        let field_names: Vec<String> = values.field_names().map(str::to_owned).collect();
        for field_name in field_names {
            let field = schema.field(&field_name)?;
            let normalized = match (&field.kind, values.get(&field_name)) {
                (FieldKind::Html, Some(Value::Text(markup))) => {
                    Value::Text(self.sanitizer.sanitize(markup))
                }
                (kind, Some(Value::Bytes(content)))
                    if kind.is_binary() && !field.is_related_through_path() =>
                {
                    let content = content.clone();
                    let store = Self::store(environment, schema, field)?;
                    Value::Text(self.keep(schema, field, &store, content).await?)
                }
                (kind, Some(Value::Text(reference)))
                    if kind.is_binary() && !field.is_related_through_path() =>
                {
                    if !ContentHash::is_valid(reference) {
                        return Err(CrisolError::Validation(format!(
                            "`{}.{field_name}` takes content bytes or a content reference",
                            schema.name
                        ))
                        .into());
                    }
                    let reference = reference.clone();
                    if self.contents.contains_key(&reference) {
                        continue;
                    }
                    let store = Self::store(environment, schema, field)?;
                    let content = store.load(&reference).await?;
                    Value::Text(self.keep(schema, field, &store, content).await?)
                }
                _ => continue,
            };
            values.insert(&field_name, normalized);
        }
        Ok(())
    }

    /// What `ir.attachment` keeps about a content this normalizer stored.
    pub fn content(&self, reference: &str) -> Option<&StoredContent> {
        self.contents.get(reference)
    }

    /// Stores a content and remembers its size and detected type.
    async fn keep(
        &mut self,
        schema: &ModelSchema,
        field: &FieldDefinition,
        store: &std::sync::Arc<dyn AttachmentStore>,
        content: Vec<u8>,
    ) -> Result<String, OrmError> {
        Self::check_size(schema, field, content.len())?;
        let checksum = store.store(&content).await?;
        let stored = StoredContent {
            checksum: checksum.clone(),
            file_size: i64::try_from(content.len()).unwrap_or(i64::MAX),
            mimetype: MimeSniffer::detect(&content, None).to_owned(),
        };
        self.contents.insert(checksum.clone(), stored);
        Ok(checksum)
    }

    fn store(
        environment: &Environment,
        schema: &ModelSchema,
        field: &FieldDefinition,
    ) -> Result<std::sync::Arc<dyn AttachmentStore>, OrmError> {
        environment.attachment_store().cloned().ok_or_else(|| {
            OrmError::Attachment(format!(
                "`{}.{}` needs an attachment store in the environment",
                schema.name, field.name
            ))
        })
    }

    fn check_size(
        schema: &ModelSchema,
        field: &FieldDefinition,
        size: usize,
    ) -> Result<(), CrisolError> {
        match field.kind {
            FieldKind::Image { max_bytes, .. } if size as u64 > max_bytes => {
                Err(CrisolError::Validation(format!(
                    "`{}.{}` accepts images up to {max_bytes} bytes, got {size}",
                    schema.name, field.name
                )))
            }
            _ => Ok(()),
        }
    }
}

impl Default for ValuesNormalizer {
    fn default() -> Self {
        Self::new()
    }
}
