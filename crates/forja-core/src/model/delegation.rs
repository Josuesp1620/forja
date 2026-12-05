/// Delegation inheritance (Odoo `_inherits`): the model owns a required
/// many2one `link_field` to `parent_model` and shows every parent field as
/// its own; values live in the parent's table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delegation {
    pub parent_model: String,
    pub link_field: String,
}

impl Delegation {
    pub fn new(parent_model: &str, link_field: &str) -> Self {
        Self {
            parent_model: parent_model.to_owned(),
            link_field: link_field.to_owned(),
        }
    }
}
