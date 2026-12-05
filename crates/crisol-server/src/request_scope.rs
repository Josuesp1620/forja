use std::sync::Arc;

use axum::http::HeaderMap;
use crisol_orm::Environment;
use crisol_security::{Authenticator, PermissionPolicy, UserContext};

use crate::{ApiError, ServerState, session_cookie::SessionCookie};

/// One authenticated request: the logged-in user and an environment with
/// their user id, companies, language and permission policy, inside one
/// transaction. The ORM enforces the policy on every operation.
pub struct RequestScope {
    pub environment: Environment,
    pub user: UserContext,
    pub policy: Arc<PermissionPolicy>,
}

impl RequestScope {
    pub async fn open(state: &ServerState, headers: &HeaderMap) -> Result<Self, ApiError> {
        let token = SessionCookie::read(headers).ok_or_else(ApiError::not_authenticated)?;
        let mut environment = Environment::begin(state.registry.clone(), &state.pool).await?;
        let user = Authenticator::resolve(&mut environment, &token).await?;
        let policy = state.permissions.policy(&mut environment, &user).await?;
        let environment = environment
            .with_user(user.user_id)
            .with_companies(user.company_ids.clone())
            .with_company(user.company_id)
            .with_language(&user.lang)
            .with_access_policy(policy.clone());
        Ok(Self {
            environment,
            user,
            policy,
        })
    }

    /// Whether the user may do an operation on a model at all.
    pub async fn may(&mut self, model: &str, operation: &str) -> Result<bool, ApiError> {
        if self.environment.registry().model(model).is_err() {
            return Ok(false);
        }
        Ok(self
            .environment
            .access_rule(model, operation)
            .await?
            .is_none_or(|rule| rule.allowed))
    }

    /// Fails unless the user may do the operation on the model at all.
    pub async fn ensure(&mut self, model: &str, operation: &str) -> Result<(), ApiError> {
        self.environment.registry().model(model)?;
        self.environment.check_operation(model, operation).await?;
        Ok(())
    }

    pub async fn commit(self) -> Result<(), ApiError> {
        Ok(self.environment.commit().await?)
    }
}
