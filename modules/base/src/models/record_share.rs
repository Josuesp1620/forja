use chrono::NaiveDate;
use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::{Group, User};

/// `crisol.share`: a record shared with a user or a role, seen through the
/// `shared` scope.
#[model(
    name = "crisol.share",
    description = "Shared record",
    order = "model, res_id",
    owner = "create_uid"
)]
pub struct RecordShare {
    pub id: i64,
    #[field(
        string = "Model",
        help = "Technical name of the model",
        required,
        index
    )]
    pub model: String,
    #[field(
        string = "Record ID",
        help = "Id of the shared record",
        required,
        index
    )]
    pub res_id: i64,
    #[field(
        string = "User",
        help = "User the record is shared with",
        index,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(
        string = "Role",
        help = "Role the record is shared with",
        index,
        on_delete = "cascade"
    )]
    pub group_id: Many2one<Group>,
    #[field(string = "Valid until", help = "Last day of the share")]
    pub date_to: Option<NaiveDate>,
}
