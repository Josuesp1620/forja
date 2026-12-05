use std::sync::Arc;

use super::{MethodExposure, MethodHandler};

/// A method declared by the module that owns it; others may override it.
#[derive(Clone)]
pub struct MethodDefinition {
    pub handler: Arc<dyn MethodHandler>,
    pub exposure: MethodExposure,
    pub description: String,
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
        }
    }
}
