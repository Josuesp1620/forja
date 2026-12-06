use crate::{CrisolError, FieldValues};

/// Writes a computed field back onto the fields it is computed from (Odoo's
/// `inverse=`). It receives the values being written (a create's whole row),
/// the field's new value among them, and returns the values of other fields
/// of the same record to write as well.
pub trait FieldInverse: Send + Sync {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError>;
}
