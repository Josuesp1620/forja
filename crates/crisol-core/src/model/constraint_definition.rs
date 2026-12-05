use std::fmt;
use std::sync::Arc;

use super::ModelConstraint;

/// A Rust validator registered on a model, run when one of its fields changes.
#[derive(Clone)]
pub struct ConstraintDefinition {
    pub name: String,
    /// Fields read for the check; a write touching none of them skips it.
    pub fields: Vec<String>,
    pub checker: Arc<dyn ModelConstraint>,
}

impl ConstraintDefinition {
    pub fn new(name: &str, fields: &[&str], checker: Arc<dyn ModelConstraint>) -> Self {
        Self {
            name: name.to_owned(),
            fields: fields.iter().map(|field| (*field).to_owned()).collect(),
            checker,
        }
    }
}

impl fmt::Debug for ConstraintDefinition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "ConstraintDefinition({}, fields: {:?})",
            self.name, self.fields
        )
    }
}

impl PartialEq for ConstraintDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.fields == other.fields
            && Arc::ptr_eq(&self.checker, &other.checker)
    }
}
