use std::collections::{BTreeMap, HashMap};

use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::SearchOptions;
use crisol_security::{AccessChecker, Permission};
use serde_json::{Value as JsonValue, json};

use crate::ApiError;
use crate::request_scope::RequestScope;

/// The window actions a user may open (those whose model they may read), as
/// the web client receives them: names in the user's language, the `path`
/// of their URL and their external identifier.
pub struct WindowActionReader;

impl WindowActionReader {
    pub const ACTION_MODEL: &'static str = "ir.actions.act_window";
    pub const IDENTIFIER_MODEL: &'static str = "ir.model.data";

    /// Readable actions by id.
    pub async fn readable(scope: &mut RequestScope) -> Result<BTreeMap<i64, JsonValue>, ApiError> {
        let rows = scope
            .environment
            .search_read(
                Self::ACTION_MODEL,
                &Domain::all(),
                &[
                    "name",
                    "path",
                    "res_model",
                    "view_mode",
                    "domain",
                    "context",
                ],
                &SearchOptions::new(),
            )
            .await?;
        let xml_ids = Self::xml_ids(scope).await?;
        let mut actions = BTreeMap::new();
        for row in rows {
            let model = Self::text(&row, "res_model", "");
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
            let view_modes: Vec<String> = Self::text(&row, "view_mode", "list,form")
                .split(',')
                .map(|mode| mode.trim().to_owned())
                .collect();
            actions.insert(
                id,
                json!({
                    "id": id,
                    "xml_id": xml_ids.get(&id).cloned().map_or(JsonValue::Bool(false), JsonValue::String),
                    "path": Self::text(&row, "path", ""),
                    "name": Self::text(&row, "name", ""),
                    "model": model,
                    "view_modes": view_modes,
                    "domain": serde_json::from_str::<JsonValue>(&Self::text(&row, "domain", "[]")).unwrap_or(json!([])),
                    "context": serde_json::from_str::<JsonValue>(&Self::text(&row, "context", "{}")).unwrap_or(json!({})),
                }),
            );
        }
        Ok(actions)
    }

    /// `module.name` of every action loaded from a data file, by action id.
    async fn xml_ids(scope: &mut RequestScope) -> Result<HashMap<i64, String>, ApiError> {
        let domain = Domain::condition("model", DomainOperator::Equal, json!(Self::ACTION_MODEL));
        let rows = scope
            .environment
            .search_read(
                Self::IDENTIFIER_MODEL,
                &domain,
                &["module", "name", "res_id"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                let action_id = row.get("res_id").and_then(Value::as_integer)?;
                let module = row.get("module").and_then(Value::as_text)?;
                let name = row.get("name").and_then(Value::as_text)?;
                Some((action_id, format!("{module}.{name}")))
            })
            .collect())
    }

    fn text(row: &FieldValues, field_name: &str, fallback: &str) -> String {
        row.get(field_name)
            .and_then(Value::as_text)
            .unwrap_or(fallback)
            .to_owned()
    }
}
