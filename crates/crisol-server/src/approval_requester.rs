use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, Operation, OrmError};
use crisol_security::UserContext;
use serde_json::{Value as JsonValue, json};

use crate::request_scope::RequestScope;
use crate::{ApiError, ServerState};

/// When an operation needs an approval, the request's transaction is rolled
/// back and the approval request is stored in a new one, addressed to the
/// approver of the first condition that names one.
pub struct ApprovalRequester;

impl ApprovalRequester {
    pub const MODEL: &'static str = "crisol.approval";
    pub const CONDITION_MODEL: &'static str = "crisol.condition";

    /// The API error of a failed operation, storing the approval request
    /// when the error asks for one.
    /// Nothing is stored while simulating another user.
    pub async fn answer(
        state: &ServerState,
        scope: &RequestScope,
        error: OrmError,
        method: Option<&str>,
        payload: JsonValue,
    ) -> ApiError {
        let OrmError::ApprovalRequired {
            model,
            operation,
            ids,
            condition_ids,
        } = &error
        else {
            return ApiError::from(error).localized(&state.translations, &scope.user.lang);
        };
        if scope.simulating {
            return ApiError::from(error);
        }
        let user = &scope.user;
        let stored = Self::store(
            state,
            user,
            model,
            operation,
            ids,
            condition_ids,
            method,
            payload,
        )
        .await;
        match stored {
            Ok(approval_id) => ApiError::from(error).with_detail("approval_id", json!(approval_id)),
            Err(failure) => failure,
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn store(
        state: &ServerState,
        user: &UserContext,
        model: &str,
        operation: &str,
        ids: &[i64],
        condition_ids: &[i64],
        method: Option<&str>,
        payload: JsonValue,
    ) -> Result<i64, ApiError> {
        let mut environment = Environment::begin(state.registry.clone(), &state.pool)
            .await?
            .with_user(user.user_id)
            .with_companies(user.company_ids.clone())
            .with_company(user.company_id)
            .with_language(&user.lang);
        let conditions = environment
            .browse(Self::CONDITION_MODEL, condition_ids.to_vec())
            .read(
                &mut environment,
                &["name", "approver_group_id", "approver_user_id"],
            )
            .await?;
        let record_ids = if operation == Operation::CREATE {
            Vec::new()
        } else {
            ids.to_vec()
        };
        let names = environment.display_names(model, &record_ids).await?;
        let mut labels: Vec<String> = record_ids
            .iter()
            .filter_map(|id| names.get(id).cloned())
            .collect();
        labels.sort();
        let description = state.registry.model(model)?.description.clone();
        let summary = match labels.is_empty() {
            true => format!("{description}: {}", method.unwrap_or(operation)),
            false => format!(
                "{description}: {} {}",
                method.unwrap_or(operation),
                labels.join(", ")
            ),
        };
        let reason: Vec<&str> = conditions
            .iter()
            .filter_map(|condition| condition.get("name").and_then(Value::as_text))
            .collect();
        let mut values = FieldValues::new()
            .with("name", summary)
            .with("model", model)
            .with("record_ids", Value::Json(json!(record_ids)))
            .with("operation", operation)
            .with("payload", Value::Json(payload))
            .with("requested_by", user.user_id)
            .with("condition_ids", Value::Ids(condition_ids.to_vec()))
            .with("reason", reason.join("\n"));
        if let Some(method) = method {
            values = values.with("method", method);
        }
        if let Some(approver) = conditions.iter().find(|condition| {
            ["approver_group_id", "approver_user_id"]
                .iter()
                .any(|field| condition.get(field).and_then(Value::as_integer).is_some())
        }) {
            for field in ["approver_group_id", "approver_user_id"] {
                if let Some(id) = approver.get(field).and_then(Value::as_integer) {
                    values = values.with(field, id);
                }
            }
        }
        let created = environment.create(Self::MODEL, vec![values]).await?;
        environment.commit().await?;
        Ok(created.ids()[0])
    }
}
