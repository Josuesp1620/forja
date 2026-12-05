use std::sync::Arc;

use crate::{CheckConstraint, ConstraintDefinition, Delegation, FieldDefinition, ModelConstraint};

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
    /// Parents whose fields this model shows through a many2one (Odoo `_inherits`).
    pub inherits: Vec<Delegation>,
    /// Field shown as the record's name (Odoo `_rec_name`); `name` when unset.
    pub rec_name: Option<String>,
    /// Rust validators run after create and write.
    pub constraints: Vec<ConstraintDefinition>,
    /// SQL `CHECK` constraints of the table.
    pub checks: Vec<CheckConstraint>,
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
            inherits: Vec::new(),
            rec_name: None,
            constraints: Vec::new(),
            checks: Vec::new(),
        }
    }

    pub fn order(mut self, order: &str) -> Self {
        self.order = order.to_owned();
        self
    }

    /// Delegation inheritance: `inherits("res.partner", "partner_id")` gives
    /// the model a required many2one `partner_id` (cascade, indexed) and every
    /// `res.partner` field, read, written, searched and ordered as its own.
    /// Creating a record creates its parent in the same batch; deleting it
    /// leaves the parent in place.
    pub fn inherits(mut self, parent_model: &str, link_field: &str) -> Self {
        self.inherits
            .push(Delegation::new(parent_model, link_field));
        self
    }

    /// The field that names a record in many2one inputs and name searches.
    pub fn rec_name(mut self, field_name: &str) -> Self {
        self.rec_name = Some(field_name.to_owned());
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

    /// Adds a Rust validator run after create and write, see `ModelConstraint`.
    pub fn constraint(
        mut self,
        name: &str,
        fields: &[&str],
        checker: Arc<dyn ModelConstraint>,
    ) -> Self {
        self.constraints
            .push(ConstraintDefinition::new(name, fields, checker));
        self
    }

    /// Adds a SQL `CHECK (expression)` constraint to the model's table.
    pub fn check(mut self, name: &str, expression: &str, message: &str) -> Self {
        self.checks
            .push(CheckConstraint::new(name, expression, message));
        self
    }
}
