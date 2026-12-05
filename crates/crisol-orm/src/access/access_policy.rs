use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use super::{AccessRule, FieldAccess};
use crate::{Environment, OrmError};

/// The future returned by an access policy.
pub type AccessFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, OrmError>> + Send + 'a>>;

/// Decides what the user of an environment may do. The ORM asks it before
/// every search, read, write, create, unlink and method call made through
/// its public API; an environment without a policy (or inside `enter_sudo`)
/// acts as the superuser. `crisol-security` implements it.
pub trait AccessPolicy: Send + Sync {
    /// The user the policy decides for.
    fn user_id(&self) -> i64;

    /// The rule of one operation on one model.
    fn rule<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        operation: &'a str,
    ) -> AccessFuture<'a, Arc<AccessRule>>;

    /// Hidden and read-only fields of a model.
    fn field_access<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> AccessFuture<'a, Arc<FieldAccess>>;

    /// Told after records of `model` are created, written or deleted (in
    /// sudo too), so changes to permissions take effect at once.
    fn records_changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> AccessFuture<'a, ()>;

    /// The same policy for another user: approvals run the approved
    /// operation as the user who asked for it.
    fn for_user<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> AccessFuture<'a, Arc<dyn AccessPolicy>>;
}
