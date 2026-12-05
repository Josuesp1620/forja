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
                "responses": { "200": { "description": "OK" }, "403": { "description": "Access denied, or approval required (code approval_required, approval_id)" }, "422": { "description": "Validation error" } }
            }})
        };
        let mut paths = serde_json::Map::new();
        paths.insert("/api/v1/session/login".into(), json!({ "post": { "summary": "Log in and receive the session cookie", "responses": { "200": { "description": "Session" }, "401": { "description": "Wrong credentials" } } } }));
        paths.insert("/api/v1/session/logout".into(), json!({ "post": { "summary": "Log out", "responses": { "204": { "description": "Logged out" } } } }));
        paths.insert("/api/v1/session".into(), json!({ "get": { "summary": "Current session", "responses": { "200": { "description": "Session" } } } }));
        paths.insert("/api/v1/menus".into(), json!({ "get": { "summary": "Menu tree", "responses": { "200": { "description": "Menus" } } } }));
        paths.insert("/api/v1/actions".into(), json!({ "get": { "summary": "Window actions the user may open", "responses": { "200": { "description": "Actions" } } } }));
        paths.insert("/api/v1/models/{model}/fields".into(), json!({ "get": { "summary": "Field metadata", "parameters": [model_parameter.clone()], "responses": { "200": { "description": "Fields" } } } }));
        paths.insert("/api/v1/models/{model}/views/{type}".into(), json!({ "get": { "summary": "Resolved view", "parameters": [model_parameter.clone(), { "name": "type", "in": "path", "required": true, "schema": { "type": "string", "enum": ["list", "form", "kanban", "search", "permission_matrix", "field_matrix", "access_explain"] } }], "responses": { "200": { "description": "View" } } } }));
        for (path, summary) in [
            ("search_read", "Search and read records"),
            ("read", "Read records by id"),
            ("create", "Create a record"),
            ("write", "Update records"),
            ("unlink", "Delete records"),
            ("name_search", "Search records by name"),
            ("read_group", "Group records with counts and sums"),
            ("history", "Audit trail of one record"),
            (
                "export",
                "Read records to export (needs the export operation)",
            ),
            (
                "import",
                "Create records from imported rows (needs the import operation)",
            ),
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
        paths.insert("/api/v1/permissions/operations/{model}".into(), json!({ "get": { "summary": "Standard and named operations of a model", "parameters": [model_parameter.clone()], "responses": { "200": { "description": "Operations" } } } }));
        paths.insert("/api/v1/permissions/explain".into(), json!({ "post": { "summary": "Why a user may or may not do an operation on a model or record", "requestBody": { "required": true, "content": { "application/json": { "schema": { "type": "object", "required": ["user_id", "model", "operation"], "properties": { "user_id": { "type": "integer" }, "model": { "type": "string" }, "operation": { "type": "string" }, "record_id": { "type": "integer" } } } } } }, "responses": { "200": { "description": "Explanation" }, "403": { "description": "Only readers of permissions" } } } }));
        paths.insert("/api/v1/permissions/simulate".into(), json!({ "post": { "summary": "What a user may do on each model", "requestBody": { "required": true, "content": { "application/json": { "schema": { "type": "object", "required": ["user_id"], "properties": { "user_id": { "type": "integer" }, "models": { "type": "array", "items": { "type": "string" } } } } } } }, "responses": { "200": { "description": "Summary" } } } }));
        paths.insert("/api/v1/permissions/grants/{id}/review".into(), json!({ "get": { "summary": "SQL of a permission and whether its plan reads the whole table", "parameters": [{ "name": "id", "in": "path", "required": true, "schema": { "type": "integer" } }], "responses": { "200": { "description": "Review" } } } }));
        paths.insert("/api/v1/permissions/privileges".into(), json!({ "get": { "summary": "Applications, privileges and roles of the user form", "responses": { "200": { "description": "Privileges" } } } }));
        Json(json!({
            "openapi": "3.1.0",
            "info": { "title": "Crisol API", "version": env!("CARGO_PKG_VERSION") },
            "paths": paths,
        }))
    }
}
