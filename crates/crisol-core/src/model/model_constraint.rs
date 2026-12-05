use crate::{CrisolError, FieldValues};

/// Validates records after a create or write (Odoo `@api.constrains`).
/// It receives the affected records with their `id` and every declared field;
/// returning an error rolls the whole operation back as a validation error.
pub trait ModelConstraint: Send + Sync {
    fn check(&self, records: &[FieldValues]) -> Result<(), CrisolError>;
}
