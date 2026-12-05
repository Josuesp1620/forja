use chrono::NaiveDate;
use crisol_core::typed::{Many2one, One2many};
use crisol_macros::model;

use super::{GrantCondition, Group, User};

/// `crisol.grant`: what a role, a user or everyone may do on a model.
/// Grants of a user are combined with OR; restrictions and prohibitions
/// are combined with AND and always win (`docs/08-permissions.md`).
#[model(
    name = "crisol.grant",
    description = "Permission",
    order = "model, effect, id"
)]
pub struct Grant {
    pub id: i64,
    #[field(
        string = "Name",
        help = "Description of the permission",
        required,
        translate
    )]
    pub name: String,
    #[field(
        string = "Active",
        help = "Only active permissions count",
        default = true
    )]
    pub active: bool,
    #[field(
        string = "Model",
        help = "Technical name of the model, or * for every model",
        required,
        index
    )]
    pub model: String,
    #[field(
        string = "Effect",
        help = "Allow grants access; Restrict keeps only the records in scope; Deny forbids the records in scope",
        selection = [("allow", "Allow"), ("restrict", "Restrict"), ("deny", "Deny")],
        required,
        default = "allow"
    )]
    pub effect: String,
    #[field(
        string = "Role",
        help = "Role the permission applies to",
        index,
        on_delete = "cascade"
    )]
    pub group_id: Many2one<Group>,
    #[field(
        string = "User",
        help = "User the permission applies to; without role nor user it applies to everyone",
        index,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(
        string = "Operations",
        help = "Comma separated: read, create, write, unlink, archive, export, import, print, a named operation, or * for all",
        required
    )]
    pub operations: String,
    #[field(
        string = "Scope",
        help = "Records the permission covers",
        selection = [
            ("all", "All records"),
            ("company", "Current company"),
            ("own", "Own records"),
            ("team", "Team records"),
            ("shared", "Shared with the user"),
            ("related", "Following a related document")
        ],
        required,
        default = "all"
    )]
    pub scope: String,
    #[field(
        string = "Related field",
        help = "Many2one whose record decides, for the related scope"
    )]
    pub related_field: Option<String>,
    #[field(
        string = "Domain",
        help = "JSON domain further limiting the records; ${user_id}, ${company_id}, ${company_ids}, ${partner_id}, ${group_ids} and ${today} are replaced",
        text
    )]
    pub domain: Option<String>,
    #[field(string = "Valid from", help = "First day the permission applies")]
    pub date_from: Option<NaiveDate>,
    #[field(string = "Valid until", help = "Last day the permission applies")]
    pub date_to: Option<NaiveDate>,
    #[field(string = "Note", help = "Why the permission exists", text)]
    pub note: Option<String>,
    #[field(
        string = "Conditions",
        help = "Limits checked on the records",
        inverse = "grant_id"
    )]
    pub condition_ids: One2many<GrantCondition>,
}
