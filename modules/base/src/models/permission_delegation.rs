use chrono::NaiveDate;
use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::model;

use super::{Group, User};

/// `crisol.delegation`: someone acts with another user's roles (all, or
/// the chosen ones) and approves for them during a period, e.g. holidays.
#[model(
    name = "crisol.delegation",
    description = "Delegation",
    order = "date_from desc, id desc",
    owner = "delegator_id"
)]
pub struct PermissionDelegation {
    pub id: i64,
    #[field(
        string = "Active",
        help = "Only active delegations count",
        default = true
    )]
    pub active: bool,
    #[field(
        string = "Delegated by",
        help = "User whose permissions are delegated",
        required,
        index,
        on_delete = "cascade"
    )]
    pub delegator_id: Many2one<User>,
    #[field(
        string = "Delegated to",
        help = "User who receives them",
        required,
        index,
        on_delete = "cascade"
    )]
    pub delegate_id: Many2one<User>,
    #[field(string = "Valid from", help = "First day of the delegation", required)]
    pub date_from: NaiveDate,
    #[field(string = "Valid until", help = "Last day of the delegation", required)]
    pub date_to: NaiveDate,
    #[field(
        string = "Roles",
        help = "Roles delegated; empty delegates every role",
        relation = "crisol_delegation_group_rel",
        column = "delegation_id",
        comodel_column = "group_id"
    )]
    pub group_ids: Many2many<Group>,
    #[field(
        string = "Approvals",
        help = "The delegate also approves requests addressed to the delegator",
        default = true
    )]
    pub include_approvals: bool,
    #[field(string = "Note", help = "Reason of the delegation", text)]
    pub note: Option<String>,
}
