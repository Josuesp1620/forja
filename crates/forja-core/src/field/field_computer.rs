use crate::{FieldValues, ForjaError, Value};

/// Computes a stored field from other fields of the same record.
/// It receives the record's current values for every declared dependency.
pub trait FieldComputer: Send + Sync {
    fn compute(&self, record: &FieldValues) -> Result<Value, ForjaError>;
}
