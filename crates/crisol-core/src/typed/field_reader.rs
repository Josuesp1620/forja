use super::FromFieldValue;
use crate::{CrisolError, FieldValues};

/// Reads one field of a record into a Rust type, naming the field in errors.
pub struct FieldReader;

impl FieldReader {
    pub fn read<T: FromFieldValue>(
        values: &FieldValues,
        model: &str,
        field_name: &str,
    ) -> Result<T, CrisolError> {
        let value = values.get(field_name).ok_or_else(|| {
            CrisolError::Validation(format!("`{model}.{field_name}` is missing from the values"))
        })?;
        T::from_field_value(value).map_err(|error| match error {
            CrisolError::Validation(message) => {
                CrisolError::Validation(format!("`{model}.{field_name}`: {message}"))
            }
            other => other,
        })
    }
}
