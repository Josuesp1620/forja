use crisol_core::typed::Many2many;
use crisol_macros::model;

use super::User;

/// `res.groups`: access groups. A group implies others (Odoo's `implied_ids`).
#[model(name = "res.groups", description = "Access group", order = "name")]
pub struct Group {
    pub id: i64,
    #[field(help = "Name of the group", required)]
    pub name: String,
    #[field(string = "Application", help = "Area the group belongs to")]
    pub category: Option<String>,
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
