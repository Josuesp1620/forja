use chrono::{DateTime, Utc};
use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};

use super::{GrantCondition, Group, User};
use crate::services::ApprovalExecutor;

/// `crisol.approval`: an operation that did not meet a condition and waits
/// for an approver. Approving runs it as the user who asked for it.
#[model(
    name = "crisol.approval",
    description = "Approval request",
    order = "id desc",
    owner = "requested_by"
)]
pub struct ApprovalRequest {
    pub id: i64,
    #[field(string = "Summary", help = "What was asked", required)]
    pub name: String,
    #[field(
        string = "Model",
        help = "Technical name of the model",
        required,
        index
    )]
    pub model: String,
    #[field(string = "Records", help = "Ids of the records")]
    pub record_ids: serde_json::Value,
    #[field(
        string = "Operation",
        help = "Operation waiting for approval",
        required
    )]
    pub operation: String,
    #[field(string = "Method", help = "Method to call once approved")]
    pub method: Option<String>,
    #[field(string = "Payload", help = "Values or arguments of the operation")]
    pub payload: serde_json::Value,
    #[field(
        string = "Status",
        help = "Where the request stands",
        selection = [
            ("pending", "To approve"),
            ("approved", "Approved"),
            ("rejected", "Rejected"),
            ("cancelled", "Cancelled"),
            ("done", "Done")
        ],
        required,
        default = "pending",
        index
    )]
    pub state: String,
    #[field(string = "Requested by", help = "User who asked", required, index)]
    pub requested_by: Many2one<User>,
    #[field(string = "Approver role", help = "Role whose members approve", index)]
    pub approver_group_id: Many2one<Group>,
    #[field(string = "Approver", help = "User who approves", index)]
    pub approver_user_id: Many2one<User>,
    #[field(
        string = "Conditions",
        help = "Conditions the operation did not meet",
        relation = "crisol_approval_condition_rel",
        column = "approval_id",
        comodel_column = "condition_id"
    )]
    pub condition_ids: Many2many<GrantCondition>,
    #[field(string = "Reason", help = "Why the approval is needed", text)]
    pub reason: Option<String>,
    #[field(string = "Decided by", help = "Who approved or rejected")]
    pub decided_by: Many2one<User>,
    #[field(string = "Decided on", help = "When it was approved or rejected")]
    pub decided_at: Option<DateTime<Utc>>,
    #[field(string = "Decision note", help = "Comment of the approver", text)]
    pub decision_note: Option<String>,
}

#[methods]
impl ApprovalRequest {
    pub const PENDING: &'static str = "pending";

    /// Approve the request and run the operation as the user who asked
    #[api(write, permission = "crisol.approval.approve")]
    async fn action_approve(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        ApprovalExecutor::approve(environment, records.ids()).await?;
        Ok(serde_json::Value::Bool(true))
    }

    /// Reject the request
    #[api(write, permission = "crisol.approval.reject")]
    async fn action_reject(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        ApprovalExecutor::decide(environment, records.ids(), "rejected").await?;
        Ok(serde_json::Value::Bool(true))
    }

    /// Withdraw the request
    #[api(write, permission = "crisol.approval.cancel")]
    async fn action_cancel(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        ApprovalExecutor::decide(environment, records.ids(), "cancelled").await?;
        Ok(serde_json::Value::Bool(true))
    }
}
