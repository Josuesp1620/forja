use axum::Json;
use axum::extract::State;
use serde_json::{Value as JsonValue, json};

use crate::ServerState;

/// `GET /api/openapi.json`: the generic API, with the installed models listed.
pub struct OpenApiEndpoint;

impl OpenApiEndpoint {
    pub async fn document(State(state): State<ServerState>) -> Json<JsonValue> {
        let models: Vec<&str> = state
            .registry
            .models()
            .map(|schema| schema.name.as_str())
            .collect();
        let model_parameter = json!({ "name": "model", "in": "path", "required": true, "schema": { "type": "string", "enum": models } });
        let record_operation = |summary: &str| {
            json!({ "post": {
                "summary": summary,
                "parameters": [model_parameter.clone()],
                "requestBody": { "required": true, "content": { "application/json": { "schema": { "type": "object" } } } },
                "responses": { "200": { "description": "OK" }, "403": { "description": "Access denied" }, "422": { "description": "Validation error" } }
            }})
        };
        let mut paths = serde_json::Map::new();
        paths.insert("/api/v1/session/login".into(), json!({ "post": { "summary": "Log in and receive the session cookie", "responses": { "200": { "description": "Session" }, "401": { "description": "Wrong credentials" } } } }));
        paths.insert("/api/v1/session/logout".into(), json!({ "post": { "summary": "Log out", "responses": { "204": { "description": "Logged out" } } } }));
        paths.insert("/api/v1/session".into(), json!({ "get": { "summary": "Current session", "responses": { "200": { "description": "Session" } } } }));
        paths.insert("/api/v1/menus".into(), json!({ "get": { "summary": "Menu tree", "responses": { "200": { "description": "Menus" } } } }));
        paths.insert("/api/v1/actions".into(), json!({ "get": { "summary": "Window actions the user may open", "responses": { "200": { "description": "Actions" } } } }));
        paths.insert("/api/v1/models/{model}/fields".into(), json!({ "get": { "summary": "Field metadata", "parameters": [model_parameter.clone()], "responses": { "200": { "description": "Fields" } } } }));
        paths.insert("/api/v1/models/{model}/views/{type}".into(), json!({ "get": { "summary": "Resolved view", "parameters": [model_parameter.clone(), { "name": "type", "in": "path", "required": true, "schema": { "type": "string", "enum": ["list", "form", "kanban", "search"] } }], "responses": { "200": { "description": "View" } } } }));
        for (path, summary) in [
            ("search_read", "Search and read records"),
            ("read", "Read records by id"),
            ("create", "Create a record"),
            ("write", "Update records"),
            ("unlink", "Delete records"),
            ("name_search", "Search records by name"),
        ] {
            paths.insert(
                format!("/api/v1/models/{{model}}/{path}"),
                record_operation(summary),
            );
        }
        paths.insert(
            "/api/v1/models/{model}/call/{method}".into(),
            record_operation("Call an exposed model method"),
        );
        Json(json!({
            "openapi": "3.1.0",
            "info": { "title": "Crisol API", "version": env!("CARGO_PKG_VERSION") },
            "paths": paths,
        }))
    }
}
