use crate::{CrisolError, Domain, DomainOperator};

/// Makes a computed field without a column searchable (Odoo's `search=`):
/// turns a condition on the field into a domain on stored fields.
pub trait FieldSearch: Send + Sync {
    fn search(
        &self,
        operator: DomainOperator,
        value: &serde_json::Value,
    ) -> Result<Domain, CrisolError>;
}
