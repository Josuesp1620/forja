use std::collections::HashMap;

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use forja_core::{Domain, FieldValues, Value};
use forja_orm::SearchOptions;
use forja_security::{AccessChecker, Permission};
use serde_json::{Value as JsonValue, json};

use crate::request_scope::RequestScope;
use crate::{ApiError, ServerState};

/// `GET /menus`: the menu tree the user may see, with the actions it opens.
pub struct MenuEndpoints;

impl MenuEndpoints {
    pub const MENU_MODEL: &'static str = "ir.ui.menu";
    pub const ACTION_MODEL: &'static str = "ir.actions.act_window";

    pub async fn list(
        State(state): State<ServerState>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let menus = scope
            .environment
            .search_read(
                Self::MENU_MODEL,
                &Domain::all(),
                &[
                    "name",
                    "parent_id",
                    "sequence",
                    "action_id",
                    "group_ids",
                    "web_icon",
                    "web_icon_color",
                ],
                &SearchOptions::new(),
            )
            .await?;
        let actions = Self::actions(&mut scope, &state).await?;
        let visible: Vec<&FieldValues> = menus
            .iter()
            .filter(|menu| match menu.get("group_ids") {
                Some(Value::Ids(groups)) if !groups.is_empty() => groups
                    .iter()
                    .any(|group| scope.user.group_ids.contains(group)),
                _ => true,
            })
            .collect();
        let tree = Self::children(&visible, None, &actions, &state, &scope.user.lang);
        scope.commit().await?;
        Ok(Json(JsonValue::Array(tree)))
    }

    /// Actions whose model the user may read, by id.
    async fn actions(
        scope: &mut RequestScope,
        state: &ServerState,
    ) -> Result<HashMap<i64, JsonValue>, ApiError> {
        let rows = scope
            .environment
            .search_read(
                Self::ACTION_MODEL,
                &Domain::all(),
                &["name", "res_model", "view_mode", "domain", "context"],
                &SearchOptions::new(),
            )
            .await?;
        let mut actions = HashMap::new();
        for row in rows {
            let model = row
                .get("res_model")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned();
            if !AccessChecker::allows(
                &mut scope.environment,
                &scope.user,
                &model,
                Permission::Read,
            )
            .await?
            {
                continue;
            }
            let id = row
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let text = |field: &str, fallback: &str| {
                row.get(field)
                    .and_then(Value::as_text)
                    .unwrap_or(fallback)
                    .to_owned()
            };
            let view_modes: Vec<String> = text("view_mode", "list,form")
                .split(',')
                .map(|mode| mode.trim().to_owned())
                .collect();
            actions.insert(
                id,
                json!({
                    "id": id,
                    "name": state.translator.translate(&scope.user.lang, &text("name", "")),
                    "model": model,
                    "view_modes": view_modes,
                    "domain": serde_json::from_str::<JsonValue>(&text("domain", "[]")).unwrap_or(json!([])),
                    "context": serde_json::from_str::<JsonValue>(&text("context", "{}")).unwrap_or(json!({})),
                }),
            );
        }
        Ok(actions)
    }

    fn children(
        menus: &[&FieldValues],
        parent: Option<i64>,
        actions: &HashMap<i64, JsonValue>,
        state: &ServerState,
        language: &str,
    ) -> Vec<JsonValue> {
        let mut children: Vec<(i64, JsonValue)> = Vec::new();
        for menu in menus
            .iter()
            .filter(|menu| menu.get("parent_id").and_then(Value::as_integer) == parent)
        {
            let id = menu
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let action_id = menu.get("action_id").and_then(Value::as_integer);
            let action = action_id
                .and_then(|action_id| actions.get(&action_id))
                .cloned();
            if action_id.is_some() && action.is_none() {
                continue;
            }
            let grandchildren = Self::children(menus, Some(id), actions, state, language);
            if action.is_none() && grandchildren.is_empty() {
                continue;
            }
            let sequence = menu
                .get("sequence")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let name = menu
                .get("name")
                .and_then(Value::as_text)
                .unwrap_or_default();
            children.push((
                sequence,
                json!({
                    "id": id,
                    "name": state.translator.translate(language, name),
                    "sequence": sequence,
                    "icon": Self::root_only(parent, menu.get("web_icon")),
                    "color": Self::root_only(parent, menu.get("web_icon_color")),
                    "action": action.unwrap_or(JsonValue::Null),
                    "children": grandchildren,
                }),
            ));
        }
        children.sort_by_key(|(sequence, _)| *sequence);
        children.into_iter().map(|(_, menu)| menu).collect()
    }

    /// App icon and color only make sense on root menus (the home screen apps).
    fn root_only(parent: Option<i64>, value: Option<&Value>) -> JsonValue {
        match (parent, value.and_then(Value::as_text)) {
            (None, Some(text)) => JsonValue::String(text.to_owned()),
            _ => JsonValue::Null,
        }
    }
}
