use axum::http::HeaderMap;
use crisol_orm::Environment;
use crisol_security::{AccessChecker, Authenticator, Permission, UserContext};

use crate::{ApiError, ServerState, session_cookie::SessionCookie};

/// One authenticated request: the logged-in user and an environment with
/// their user id, companies and language, inside one transaction.
pub struct RequestScope {
    pub environment: Environment,
    pub user: UserContext,
}

impl RequestScope {
    pub async fn open(state: &ServerState, headers: &HeaderMap) -> Result<Self, ApiError> {
        let token = SessionCookie::read(headers).ok_or_else(ApiError::not_authenticated)?;
        let mut environment = Environment::begin(state.registry.clone(), &state.pool).await?;
        let user = Authenticator::resolve(&mut environment, &token).await?;
        let environment = environment
            .with_user(user.user_id)
            .with_companies(user.company_ids.clone())
            .with_company(user.company_id)
            .with_language(&user.lang);
        Ok(Self { environment, user })
    }

    pub async fn ensure(&mut self, model: &str, permission: Permission) -> Result<(), ApiError> {
        AccessChecker::ensure(&mut self.environment, &self.user, model, permission).await?;
        Ok(())
    }

    pub async fn commit(self) -> Result<(), ApiError> {
        Ok(self.environment.commit().await?)
    }
}
