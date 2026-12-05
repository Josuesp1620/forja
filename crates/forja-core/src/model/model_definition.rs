use crate::FieldDefinition;

/// A new model declared by a module (Odoo `_name`).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelDefinition {
    pub name: String,
    pub description: String,
    /// Default order, e.g. `"date_order desc, id desc"`.
    pub order: String,
    pub fields: Vec<FieldDefinition>,
}

impl ModelDefinition {
    pub const DEFAULT_ORDER: &'static str = "id";

    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_owned(),
            description: description.to_owned(),
            order: Self::DEFAULT_ORDER.to_owned(),
            fields: Vec::new(),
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
}
