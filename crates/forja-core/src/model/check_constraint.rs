/// A SQL `CHECK` constraint of a model's table (Odoo `_sql_constraints`).
/// The expression is trusted SQL written by the module, never user input;
/// a violation is reported as a validation error with `message`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckConstraint {
    pub name: String,
    pub expression: String,
    pub message: String,
}

impl CheckConstraint {
    pub fn new(name: &str, expression: &str, message: &str) -> Self {
        Self {
            name: name.to_owned(),
            expression: expression.to_owned(),
            message: message.to_owned(),
        }
    }
}
