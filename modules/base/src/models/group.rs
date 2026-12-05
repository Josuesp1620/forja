use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::model;

use super::{GroupPrivilege, User};

/// `res.groups`: roles. A role implies others (Odoo's `implied_ids`) and may
/// be one option of a privilege of the user form.
#[model(
    name = "res.groups",
    description = "Role",
    order = "privilege_id, sequence, name"
)]
pub struct Group {
    pub id: i64,
    #[field(help = "Name of the role", required, translate)]
    pub name: String,
    #[field(
        string = "Privilege",
        help = "Line of the user form this role is an option of",
        index
    )]
    pub privilege_id: Many2one<GroupPrivilege>,
    #[field(
        string = "Sequence",
        help = "Order among the options of the privilege",
        default = 10
    )]
    pub sequence: i64,
    #[field(string = "Comment", help = "What the role is for", text, translate)]
    pub comment: Option<String>,
    #[field(
        string = "Share Group",
        help = "Group of external users (portal, public)",
        default = false
    )]
    pub share: bool,
    #[field(
        string = "Implied groups",
        help = "Members also get these groups",
        relation = "res_groups_implied_rel",
        column = "gid",
        comodel_column = "hid"
    )]
    pub implied_ids: Many2many<Group>,
    #[field(
        string = "Users",
        help = "Direct members",
        relation = "res_groups_users_rel",
        column = "gid",
        comodel_column = "uid"
    )]
    pub user_ids: Many2many<User>,
}
