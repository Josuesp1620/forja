use forja_core::{FieldValues, Value};
use forja_orm::Environment;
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
        environment.create(Self::MODEL, vec![entry]).await?;
        Ok(())
    }
}
