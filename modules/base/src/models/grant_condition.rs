use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::Grant;

/// `crisol.condition`: a limit of a grant for one operation (confirm up to
/// 5,000; discount up to 10 %). Records that do not meet it are refused.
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
}
