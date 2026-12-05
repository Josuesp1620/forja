use chrono::Utc;
use crisol_core::{CodeTerm, CrisolError, FieldValues, Value};
use crisol_orm::sql::JsonValueReader;
use crisol_orm::{Environment, GrantedApproval, Operation, OrmError};

/// Decides approval requests. Approving runs the operation that waited, as
/// the user who asked for it, with the approved records let through the
/// conditions that asked for the approval.
pub struct ApprovalExecutor;

impl ApprovalExecutor {
    pub const MODEL: &'static str = "crisol.approval";
    pub const APPROVED: &'static str = "approved";
    pub const DONE: &'static str = "done";
    pub const NOT_PENDING: CodeTerm =
        CodeTerm::new("base", "Only pending requests can be decided.", file!());
    const FIELDS: [&'static str; 7] = [
        "state",
        "model",
        "record_ids",
        "operation",
        "method",
        "payload",
        "requested_by",
    ];

    pub async fn approve(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        Self::decide(environment, ids, Self::APPROVED).await?;
        environment.enter_sudo();
        let requests = environment
            .browse(Self::MODEL, ids.to_vec())
            .read(environment, &Self::FIELDS)
            .await;
        environment.leave_sudo();
        for request in requests? {
            Self::run(environment, &request).await?;
            let id = request
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            environment.enter_sudo();
            let marked = environment
                .browse(Self::MODEL, vec![id])
                .write(environment, FieldValues::new().with("state", Self::DONE))
                .await;
            environment.leave_sudo();
            marked?;
        }
        Ok(())
    }

    /// Sets the decision of pending requests (approved, rejected, cancelled).
    pub async fn decide(
        environment: &mut Environment,
        ids: &[i64],
        state: &str,
    ) -> Result<(), OrmError> {
        environment.enter_sudo();
        let decided = Self::write_decision(environment, ids, state).await;
        environment.leave_sudo();
        decided
    }

    async fn write_decision(
        environment: &mut Environment,
        ids: &[i64],
        state: &str,
    ) -> Result<(), OrmError> {
        let records = environment.browse(Self::MODEL, ids.to_vec());
        let current = records.read(environment, &["state"]).await?;
        if current
            .iter()
            .any(|record| record.get("state").and_then(Value::as_text) != Some("pending"))
        {
            return Err(CrisolError::Validation(Self::NOT_PENDING.source.to_owned()).into());
        }
        let mut values = FieldValues::new()
            .with("state", state)
            .with("decided_at", Value::DateTime(Utc::now()));
        if let Some(user_id) = environment.user_id() {
            values = values.with("decided_by", user_id);
        }
        records.write(environment, values).await
    }

    /// Runs the operation of one request as its requester.
    async fn run(environment: &mut Environment, request: &FieldValues) -> Result<(), OrmError> {
        let text = |field: &str| {
            request
                .get(field)
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        };
        let (model, operation, method) = (text("model"), text("operation"), text("method"));
        let record_ids: Vec<i64> = match request.get("record_ids") {
            Some(Value::Json(serde_json::Value::Array(items))) => {
                items.iter().filter_map(serde_json::Value::as_i64).collect()
            }
            _ => Vec::new(),
        };
        let payload = match request.get("payload") {
            Some(Value::Json(json)) => json.clone(),
            _ => serde_json::Value::Null,
        };
        let requester = request
            .get("requested_by")
            .and_then(Value::as_integer)
            .unwrap_or_default();
        let previous = match environment.access_policy().cloned() {
            Some(policy) => {
                let requester_policy = policy.for_user(environment, requester).await?;
                Some(environment.set_access_policy(Some(requester_policy)))
            }
            None => None,
        };
        environment.grant_approval(GrantedApproval::new(&model, &operation, record_ids.clone()));
        let ran = Self::perform(
            environment,
            &model,
            &operation,
            &method,
            record_ids,
            payload,
        )
        .await;
        if let Some(previous) = previous {
            environment.set_access_policy(previous);
        }
        ran
    }

    async fn perform(
        environment: &mut Environment,
        model: &str,
        operation: &str,
        method: &str,
        record_ids: Vec<i64>,
        payload: serde_json::Value,
    ) -> Result<(), OrmError> {
        let records = environment.browse(model, record_ids);
        if !method.is_empty() {
            records.call(environment, method, payload).await?;
            return Ok(());
        }
        match operation {
            Operation::CREATE => {
                let values = Self::values(environment, model, &payload)?;
                environment.create(model, vec![values]).await?;
            }
            Operation::WRITE | Operation::ARCHIVE => {
                let values = Self::values(environment, model, &payload)?;
                records.write(environment, values).await?;
            }
            Operation::UNLINK => records.unlink(environment).await?,
            _ => {
                environment
                    .ensure_operation(model, operation, records.ids())
                    .await?
            }
        }
        Ok(())
    }

    /// The JSON values of the request, typed after the model's fields.
    fn values(
        environment: &Environment,
        model: &str,
        payload: &serde_json::Value,
    ) -> Result<FieldValues, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut values = FieldValues::new();
        if let serde_json::Value::Object(object) = payload {
            for (field_name, json) in object {
                let field = schema.field(field_name)?;
                values.insert(field_name, JsonValueReader::read(&field.kind, json)?);
            }
        }
        Ok(values)
    }
}
