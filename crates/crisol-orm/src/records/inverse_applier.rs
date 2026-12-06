use crisol_core::{CrisolError, FieldComputation, FieldValues};

use super::ValuesValidator;
use crate::ModelSchema;

/// Runs the inverses of the computed fields being written (Odoo's
/// `inverse=`): their values are checked, the values each inverse gives
/// join the write, and fields without a column leave it.
pub struct InverseApplier;

impl InverseApplier {
    pub fn apply(schema: &ModelSchema, values: &mut FieldValues) -> Result<(), CrisolError> {
        for field in schema.fields() {
            let Some(FieldComputation::SameRecord {
                inverse: Some(inverse),
                stored,
                ..
            }) = &field.computation
            else {
                continue;
            };
            if !values.contains(&field.name) {
                continue;
            }
            let produced = inverse.inverse(values)?;
            ValuesValidator::check_writable(schema, &produced)?;
            if !stored {
                values.remove(&field.name);
            }
            for (field_name, value) in produced.iter() {
                values.insert(field_name, value.clone());
            }
        }
        Ok(())
    }
}
