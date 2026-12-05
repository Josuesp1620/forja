use crate::FieldDefinition;

/// Fields that a module adds to (or redefines on) an existing model (Odoo `_inherit`).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelExtension {
    pub model: String,
    pub fields: Vec<FieldDefinition>,
}

impl ModelExtension {
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_owned(),
            fields: Vec::new(),
        }
    }

    pub fn field(mut self, field: FieldDefinition) -> Self {
        self.fields.push(field);
        self
    }
}
