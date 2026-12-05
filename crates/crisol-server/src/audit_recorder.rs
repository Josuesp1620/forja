use crisol_core::{FieldValues, Value};
use crisol_orm::Environment;
use serde_json::Value as Json;

use crate::ApiError;

/// Writes one `audit.log` entry per API change.
pub struct AuditRecorder;

impl AuditRecorder {
    pub const MODEL: &'static str = "audit.log";

    pub async fn record(
        environment: &mut Environment,
        model: &str,
        record_ids: &[i64],
        operation: &str,
        method: Option<&str>,
        changes: Json,
    ) -> Result<(), ApiError> {
        let mut entry = FieldValues::new()
            .with("model", model)
            .with("record_ids", Value::Json(Json::from(record_ids.to_vec())))
            .with("operation", operation)
            .with("changes", Value::Json(changes));
        if let Some(user_id) = environment.user_id() {
            entry = entry.with("user_id", user_id);
        }
        if let Some(method) = method {
            entry = entry.with("method", method);
        }
        environment.enter_sudo();
        let created = environment.create(Self::MODEL, vec![entry]).await;
        environment.leave_sudo();
        created?;
        Ok(())
    }

    /// One entry per record with `{ field: { "old": ..., "new": ... } }` for
    /// every field whose value really changed, so the history can show both.
    pub async fn record_changes(
        environment: &mut Environment,
        model: &str,
        previous_records: &[FieldValues],
        written: &FieldValues,
    ) -> Result<(), ApiError> {
        for previous in previous_records {
            let mut changes = serde_json::Map::new();
            for (field_name, new_value) in written.iter() {
                let old_value = previous.get(field_name).unwrap_or(&Value::Null);
                if old_value != new_value {
                    changes.insert(field_name.to_owned(), serde_json::json!({ "old": old_value.to_json(), "new": new_value.to_json() }));
                }
            }
            if changes.is_empty() {
                continue;
            }
            let record_id = previous
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            Self::record(
                environment,
                model,
                &[record_id],
                "write",
                None,
                Json::Object(changes),
            )
            .await?;
        }
        Ok(())
    }
}
