use chrono::NaiveDate;
use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::{Group, User};

/// `crisol.field.access`: hides a field or makes it read-only for a role, a
/// user or everyone. A user's own entries win over their roles' entries,
/// which win over entries for everyone; at the same level the most
/// permissive wins.
#[model(
    name = "crisol.field.access",
    description = "Field access",
    order = "model, field, id"
)]
pub struct FieldPermission {
    pub id: i64,
    #[field(string = "Active", help = "Only active entries count", default = true)]
    pub active: bool,
    #[field(
        string = "Model",
        help = "Technical name of the model",
        required,
        index
    )]
    pub model: String,
    #[field(string = "Field", help = "Technical name of the field", required)]
    pub field: String,
    #[field(
        string = "Role",
        help = "Role the entry applies to",
        index,
        on_delete = "cascade"
    )]
    pub group_id: Many2one<Group>,
    #[field(
        string = "User",
        help = "User the entry applies to; without role nor user it applies to everyone",
        index,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(
        string = "Access",
        help = "Hidden fields are left out of reads, views and exports; read-only fields refuse writes",
        selection = [("hidden", "Hidden"), ("readonly", "Read-only"), ("editable", "Editable")],
        required,
        default = "hidden"
    )]
    pub level: String,
    #[field(string = "Valid from", help = "First day the entry applies")]
    pub date_from: Option<NaiveDate>,
    #[field(string = "Valid until", help = "Last day the entry applies")]
    pub date_to: Option<NaiveDate>,
}
