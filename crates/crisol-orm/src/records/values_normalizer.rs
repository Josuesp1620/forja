use crisol_core::{CrisolError, FieldDefinition, FieldKind, FieldValues, Value};

use super::HtmlSanitizer;
use crate::{ContentHash, Environment, ModelSchema, OrmError};

/// Rewrites written values into their stored form before they reach SQL:
/// HTML is sanitized and binary content goes to the attachment store, leaving
/// its reference. One normalizer serves every row of a create or write.
pub struct ValuesNormalizer {
    sanitizer: HtmlSanitizer,
}

impl ValuesNormalizer {
    pub fn new() -> Self {
        Self {
            sanitizer: HtmlSanitizer::new(),
        }
    }

    pub async fn normalize(
        &self,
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
                (FieldKind::Binary | FieldKind::Image { .. }, Some(Value::Bytes(content))) => {
                    Self::check_size(schema, field, content.len())?;
                    let store = environment.attachment_store().ok_or_else(|| {
                        OrmError::Attachment(format!(
                            "`{}.{field_name}` needs an attachment store in the environment",
                            schema.name
                        ))
                    })?;
                    Value::Text(store.store(content).await?)
                }
                (FieldKind::Binary | FieldKind::Image { .. }, Some(Value::Text(reference)))
                    if !ContentHash::is_valid(reference) =>
                {
                    return Err(CrisolError::Validation(format!(
                        "`{}.{field_name}` takes content bytes or a content reference",
                        schema.name
                    ))
                    .into());
                }
                _ => continue,
            };
            values.insert(&field_name, normalized);
        }
        Ok(())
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
