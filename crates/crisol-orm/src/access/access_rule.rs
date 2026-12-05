use super::ApprovalCondition;
use crate::sql::SqlFragment;

/// What a user may do with one operation on one model, compiled once and
/// cached: whether the operation is granted at all, and on which records.
#[derive(Debug, Clone)]
pub struct AccessRule {
    pub model: String,
    pub operation: String,
    /// Some grant gives the operation and no prohibition takes it away.
    pub allowed: bool,
    /// Records the operation applies to; `None` means every record.
    pub predicate: Option<SqlFragment>,
    /// The predicate without the conditions that ask for approval: records
    /// in it but not in `predicate` need an approval. `None` when no
    /// condition asks for one.
    pub relaxed: Option<SqlFragment>,
    pub approval_conditions: Vec<ApprovalCondition>,
}

impl AccessRule {
    /// Every record, as the superuser sees them.
    pub fn unrestricted(model: &str, operation: &str) -> Self {
        Self {
            model: model.to_owned(),
            operation: operation.to_owned(),
            allowed: true,
            predicate: None,
            relaxed: None,
            approval_conditions: Vec::new(),
        }
    }

    pub fn denied(model: &str, operation: &str) -> Self {
        Self {
            allowed: false,
            predicate: Some(SqlFragment::constant(false)),
            ..Self::unrestricted(model, operation)
        }
    }

    /// The record condition to add to queries, `None` when it holds for all.
    pub fn record_predicate(&self) -> Option<&SqlFragment> {
        self.predicate
            .as_ref()
            .filter(|predicate| !predicate.is_true())
    }
}
