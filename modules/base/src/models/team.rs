use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::model;

use super::{Company, User};

/// `crisol.team`: a leader and members. The `team` scope covers the records
/// owned by anyone in a team the user leads or belongs to.
#[model(
    name = "crisol.team",
    description = "Team",
    order = "name",
    owner = "leader_id"
)]
pub struct Team {
    pub id: i64,
    #[field(string = "Name", help = "Name of the team", required, translate)]
    pub name: String,
    #[field(
        string = "Active",
        help = "Archived teams give no access",
        default = true
    )]
    pub active: bool,
    #[field(string = "Leader", help = "Who leads the team", index)]
    pub leader_id: Many2one<User>,
    #[field(
        string = "Members",
        help = "Users of the team",
        relation = "crisol_team_member_rel",
        column = "team_id",
        comodel_column = "user_id"
    )]
    pub member_ids: Many2many<User>,
    #[field(string = "Company", help = "Company of the team")]
    pub company_id: Many2one<Company>,
}
