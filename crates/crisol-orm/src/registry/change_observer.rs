use std::future::Future;
use std::pin::Pin;

use crate::{Environment, OrmError};

/// The future returned by a change observer.
pub type ChangeFuture<'a> = Pin<Box<dyn Future<Output = Result<(), OrmError>> + Send + 'a>>;

/// Told after records of the models it watches are created, written or
/// deleted, whoever does it (superuser included). Registered with
/// `RegistryBuilder::change_observer`; base uses it to invalidate the
/// permission caches of every process.
pub trait ChangeObserver: Send + Sync {
    /// The models it watches.
    fn models(&self) -> &[&'static str];

    fn changed<'a>(&'a self, environment: &'a mut Environment, model: &'a str) -> ChangeFuture<'a>;
}
