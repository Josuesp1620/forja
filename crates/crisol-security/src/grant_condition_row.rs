use serde::Deserialize;

/// A `crisol.condition` of a loaded grant.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GrantConditionRow {
    pub id: i64,
    pub operation: String,
    pub rule: String,
    pub otherwise: String,
}

impl GrantConditionRow {
    pub const APPROVAL: &'static str = "approval";

    pub fn asks_approval(&self) -> bool {
        self.otherwise == Self::APPROVAL
    }
}
