use std::future::Future;
use std::pin::Pin;

use crisol_core::FieldValues;

use crate::{Environment, OrmError};

/// The future returned by a defaults provider.
pub type DefaultsFuture<'a> =
    Pin<Box<dyn Future<Output = Result<FieldValues, OrmError>> + Send + 'a>>;

/// Supplies default values stored as data, such as Odoo's `ir.default`.
/// Called once per create call and model, before field defaults; values the
/// caller passes always win. Registered with `RegistryBuilder::defaults_provider`.
pub trait DefaultsProvider: Send + Sync {
    fn defaults<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> DefaultsFuture<'a>;
}
