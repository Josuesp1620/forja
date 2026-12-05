use std::sync::Arc;

use super::{MethodExposure, MethodHandler};

/// One implementation in a chain and the module that contributed it.
#[derive(Clone)]
pub struct MethodLink {
    pub module: String,
    pub handler: Arc<dyn MethodHandler>,
}

/// Every implementation of a method, from the original (index 0) to the
/// override of the last loaded module. Calls enter at the last link.
#[derive(Clone)]
pub struct MethodChain {
    pub model: String,
    pub method: String,
    pub exposure: MethodExposure,
    pub description: String,
    links: Arc<[MethodLink]>,
}

impl MethodChain {
    pub fn new(
        model: &str,
        method: &str,
        exposure: MethodExposure,
        description: &str,
        links: Vec<MethodLink>,
    ) -> Self {
        Self {
            model: model.to_owned(),
            method: method.to_owned(),
            exposure,
            description: description.to_owned(),
            links: links.into(),
        }
    }

    pub fn link(&self, position: usize) -> &MethodLink {
        &self.links[position]
    }

    pub fn len(&self) -> usize {
        self.links.len()
    }

    pub fn is_empty(&self) -> bool {
        self.links.is_empty()
    }

    /// Modules in call order: the outermost override first, the original last.
    pub fn call_order(&self) -> Vec<&str> {
        self.links
            .iter()
            .rev()
            .map(|link| link.module.as_str())
            .collect()
    }
}
