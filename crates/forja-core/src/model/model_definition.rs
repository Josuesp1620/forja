use crate::FieldDefinition;

/// A new model declared by a module (Odoo `_name`).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelDefinition {
    pub name: String,
    pub description: String,
    /// Default order, e.g. `"date_order desc, id desc"`.
    pub order: String,
    pub fields: Vec<FieldDefinition>,
    /// Column groups that must be unique together, enforced by a unique index.
    pub unique_constraints: Vec<Vec<String>>,
}

impl ModelDefinition {
    pub const DEFAULT_ORDER: &'static str = "id";

    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_owned(),
            description: description.to_owned(),
            order: Self::DEFAULT_ORDER.to_owned(),
            fields: Vec::new(),
            unique_constraints: Vec::new(),
        }
    }

    pub fn order(mut self, order: &str) -> Self {
        self.order = order.to_owned();
        self
    }

    pub fn field(mut self, field: FieldDefinition) -> Self {
        self.fields.push(field);
        self
    }

    pub fn unique(mut self, field_names: &[&str]) -> Self {
        self.unique_constraints
            .push(field_names.iter().map(|name| (*name).to_owned()).collect());
        self
    }
}
