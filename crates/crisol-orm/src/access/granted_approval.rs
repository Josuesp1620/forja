/// Records an approver already accepted for one operation: the conditions
/// that asked for the approval are not checked again for them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantedApproval {
    pub model: String,
    pub operation: String,
    pub ids: Vec<i64>,
}

impl GrantedApproval {
    pub fn new(model: &str, operation: &str, ids: Vec<i64>) -> Self {
        Self {
            model: model.to_owned(),
            operation: operation.to_owned(),
            ids,
        }
    }

    pub fn covers(&self, model: &str, operation: &str, id: i64) -> bool {
        self.model == model && self.operation == operation && self.ids.contains(&id)
    }
}
