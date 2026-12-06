use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use crisol_orm::Environment;
use crisol_security::{Authenticator, DeviceTracker, UserContext};
use serde_json::{Value as JsonValue, json};

use crate::request_client::RequestClient;
use crate::request_scope::RequestScope;
use crate::requests::LoginRequest;
use crate::serialization::DisplayNames;
use crate::session_cookie::SessionCookie;
use crate::{ApiError, ServerState};

/// Login, logout and the current session.
pub struct SessionEndpoints;

impl SessionEndpoints {
    pub const COMPANY_MODEL: &'static str = "res.company";

    pub async fn login(
        State(state): State<ServerState>,
        headers: HeaderMap,
        Json(request): Json<LoginRequest>,
    ) -> Result<Response, ApiError> {
        let mut environment = Environment::begin(state.registry.current(), &state.pool).await?;
        let (token, user) =
            Authenticator::login(&mut environment, request.login.trim(), &request.password).await?;
        DeviceTracker::register(
            &mut environment,
            user.user_id,
            &token,
            &RequestClient::describe(&headers),
        )
        .await?;
        let body = Self::describe(&mut environment, &user).await?;
        environment.commit().await?;
        let mut response = Json(body).into_response();
        response.headers_mut().insert(
            header::SET_COOKIE,
            SessionCookie::set(&token, state.secure_cookie),
        );
        Ok(response)
    }

    pub async fn logout(
        State(state): State<ServerState>,
        headers: HeaderMap,
    ) -> Result<Response, ApiError> {
        if let Some(token) = SessionCookie::read(&headers) {
            let mut environment = Environment::begin(state.registry.current(), &state.pool).await?;
            Authenticator::logout(&mut environment, &token).await?;
            environment.commit().await?;
        }
        let mut response = StatusCode::NO_CONTENT.into_response();
        response
            .headers_mut()
            .insert(header::SET_COOKIE, SessionCookie::clear());
        Ok(response)
    }

    pub async fn current(
        State(state): State<ServerState>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let body = Self::describe(&mut scope.environment, &scope.user).await?;
        scope.commit().await?;
        Ok(Json(body))
    }

    async fn describe(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<JsonValue, ApiError> {
        let names =
            DisplayNames::resolve(environment, Self::COMPANY_MODEL, &user.company_ids).await?;
        let company =
            |id: i64| json!({ "id": id, "name": names.get(&id).cloned().unwrap_or_default() });
        Ok(json!({
            "user": { "id": user.user_id, "name": user.name, "login": user.login, "lang": user.lang },
            "company": company(user.company_id),
            "companies": user.company_ids.iter().map(|id| company(*id)).collect::<Vec<_>>(),
            "groups": user.group_xml_ids,
        }))
    }
}
