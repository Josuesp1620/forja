use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::Group;

/// `ir.model.access`: what a group may do with a model. No group means everyone.
#[model(
    name = "ir.model.access",
    description = "Model access",
    order = "model, id"
)]
pub struct ModelAccess {
    pub id: i64,
    #[field(help = "Description of the rule", required)]
    pub name: String,
    #[field(help = "Technical name of the model", required, index)]
    pub model: String,
    #[field(
        string = "Group",
        help = "Group the rule applies to; empty means every user"
    )]
    pub group_id: Many2one<Group>,
    #[field(string = "Read", help = "May read records", default = false)]
    pub perm_read: bool,
    #[field(string = "Write", help = "May modify records", default = false)]
    pub perm_write: bool,
    #[field(string = "Create", help = "May create records", default = false)]
    pub perm_create: bool,
    #[field(string = "Delete", help = "May delete records", default = false)]
    pub perm_unlink: bool,
}
