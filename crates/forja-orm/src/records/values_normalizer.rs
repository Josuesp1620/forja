use forja_core::{FieldKind, FieldValues, Value};

use super::HtmlSanitizer;
use crate::{Environment, ModelSchema, OrmError};

/// Rewrites written values into their stored form before they reach SQL:
/// HTML is sanitized. One normalizer serves every row of a create or write.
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
        _environment: &mut Environment,
        schema: &ModelSchema,
        values: &mut FieldValues,
    ) -> Result<(), OrmError> {
        let field_names: Vec<String> = values.field_names().map(str::to_owned).collect();
        for field_name in field_names {
            let field = schema.field(&field_name)?;
            if let (FieldKind::Html, Some(Value::Text(markup))) =
                (&field.kind, values.get(&field_name))
            {
                let clean = self.sanitizer.sanitize(markup);
                values.insert(&field_name, Value::Text(clean));
            }
        }
        Ok(())
    }
}

impl Default for ValuesNormalizer {
    fn default() -> Self {
        Self::new()
    }
}
