use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::{Grant, Group, User};

/// `crisol.condition`: a limit of a grant for one operation (confirm up to
/// 5,000; discount up to 10 %). Records that do not meet it are refused or,
/// with `otherwise = approval`, wait for an approver.
#[model(
    name = "crisol.condition",
    description = "Permission condition",
    order = "grant_id, id"
)]
pub struct GrantCondition {
    pub id: i64,
    #[field(
        string = "Permission",
        help = "Permission the condition limits",
        required,
        index,
        on_delete = "cascade"
    )]
    pub grant_id: Many2one<Grant>,
    #[field(
        string = "Name",
        help = "What the condition checks",
        required,
        translate
    )]
    pub name: String,
    #[field(
        string = "Operation",
        help = "Operation the condition applies to",
        required
    )]
    pub operation: String,
    #[field(
        string = "Rule",
        help = "JSON domain the records must meet",
        text,
        required
    )]
    pub rule: String,
    #[field(
        string = "Otherwise",
        help = "What happens when a record does not meet the rule",
        selection = [("deny", "Refuse"), ("approval", "Ask for approval")],
        required,
        default = "deny"
    )]
    pub otherwise: String,
    #[field(string = "Approver role", help = "Role whose members approve")]
    pub approver_group_id: Many2one<Group>,
    #[field(string = "Approver", help = "User who approves")]
    pub approver_user_id: Many2one<User>,
}
