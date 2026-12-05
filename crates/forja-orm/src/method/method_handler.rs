use std::future::Future;
use std::pin::Pin;

use crate::{Environment, NextMethod, OrmError, RecordSet};

/// The future returned by a method handler.
pub type MethodFuture<'a> =
    Pin<Box<dyn Future<Output = Result<serde_json::Value, OrmError>> + Send + 'a>>;

/// One implementation of a model method. The original definition and every
/// override implement this trait; `next` is Odoo's `super()`.
pub trait MethodHandler: Send + Sync {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
        next: NextMethod,
    ) -> MethodFuture<'a>;
}
