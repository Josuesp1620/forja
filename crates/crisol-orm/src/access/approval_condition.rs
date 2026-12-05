use crate::sql::SqlFragment;

/// A condition whose failure asks for an approval instead of refusing.
#[derive(Debug, Clone)]
pub struct ApprovalCondition {
    /// The `crisol.condition` record.
    pub condition_id: i64,
    /// True on the records that meet the condition.
    pub predicate: SqlFragment,
}
