use serde::Serialize;

/// Whether the record meets one condition of a grant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConditionVerdict {
    pub id: i64,
    pub operation: String,
    pub rule: String,
    /// `None` without record.
    pub met: Option<bool>,
}
