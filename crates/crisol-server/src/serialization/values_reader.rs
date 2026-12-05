use crisol_core::{FieldKind, FieldValues};
use crisol_orm::ModelSchema;
use crisol_orm::sql::JsonValueReader;
use serde_json::{Map, Value as Json};

use crate::ApiError;

/// Reads the `values` of a create or write request into typed values,
/// refusing magic, computed and sensitive fields.
pub struct ValuesReader;

impl ValuesReader {
    pub fn read(schema: &ModelSchema, values: &Map<String, Json>) -> Result<FieldValues, ApiError> {
        let mut typed = FieldValues::new();
        for (field_name, json) in values {
            let field = schema.field(field_name)?;
            if ModelSchema::is_magic(field_name) || field.is_computed() || field.sensitive {
                return Err(ApiError::validation(format!(
                    "`{field_name}` cannot be set through the API"
                )));
            }
            if matches!(field.kind, FieldKind::One2many { .. }) {
                return Err(ApiError::validation(format!(
                    "`{field_name}` lines are edited on their own model"
                )));
            }
            typed.insert(field_name, JsonValueReader::read(&field.kind, json)?);
        }
        Ok(typed)
    }
}
