use std::sync::Arc;

use super::{MethodExposure, MethodHandler};

/// A method declared by the module that owns it; others may override it.
#[derive(Clone)]
pub struct MethodDefinition {
    pub handler: Arc<dyn MethodHandler>,
    pub exposure: MethodExposure,
    pub description: String,
    /// The named permission that guards the method (`sale.order.confirm`).
    pub permission: Option<String>,
}

impl MethodDefinition {
    pub fn new(
        handler: Arc<dyn MethodHandler>,
        exposure: MethodExposure,
        description: &str,
    ) -> Self {
        Self {
            handler,
            exposure,
            description: description.to_owned(),
            permission: None,
        }
    }

    /// Guards the method with a named permission, `<model>.<operation>`:
    /// callers need that operation on the records instead of read or write.
    pub fn permission(mut self, permission: &str) -> Self {
        self.permission = Some(permission.to_owned());
        self
    }
}
