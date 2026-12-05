use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use crisol_core::DomainParser;
use crisol_orm::{MethodExposure, Operation, SearchOptions};
use serde_json::{Value as JsonValue, json};

use crate::approval_requester::ApprovalRequester;
use crate::audit_recorder::AuditRecorder;
use crate::language_activation::LanguageActivation;
use crate::request_scope::RequestScope;
use crate::requests::{
    CallRequest, CreateRequest, ExportRequest, IdsRequest, ImportRequest, NameSearchRequest,
    ReadRequest, SearchReadRequest, WriteRequest,
};
use crate::serialization::{RecordSerializer, ValuesReader};
use crate::{ApiError, ServerState};

/// CRUD, name search and method calls on any model. The ORM enforces the
/// user's permissions; every change gets an audit entry, and operations
/// that need an approval store an approval request.
pub struct RecordEndpoints;

impl RecordEndpoints {
    pub async fn search_read(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<SearchReadRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let schema = state.registry.model(&model)?;
        let domain = DomainParser::parse(&request.domain)?;
        let mut options = SearchOptions::new().limit(
            request
                .limit
                .unwrap_or(SearchReadRequest::MAX_LIMIT)
                .min(SearchReadRequest::MAX_LIMIT),
        );
        if let Some(order) = &request.order {
            options = options.order(order);
        }
        if let Some(offset) = request.offset {
            options = options.offset(offset);
        }
        let fields: Vec<&str> = request.fields.iter().map(String::as_str).collect();
        let records = scope
            .environment
            .search_read(&model, &domain, &fields, &options)
            .await?;
        let total = scope.environment.search_count(&model, &domain).await?;
        let records = RecordSerializer::serialize(&mut scope.environment, schema, &records).await?;
        scope.commit().await?;
        Ok(Json(json!({ "records": records, "total": total })))
    }

    pub async fn read(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<ReadRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let schema = state.registry.model(&model)?;
        let fields: Vec<&str> = request.fields.iter().map(String::as_str).collect();
        let records = scope
            .environment
            .browse(&model, request.ids)
            .read(&mut scope.environment, &fields)
            .await?;
        let records = RecordSerializer::serialize(&mut scope.environment, schema, &records).await?;
        scope.commit().await?;
        Ok(Json(json!({ "records": records })))
    }

    pub async fn create(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<CreateRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let values = ValuesReader::read(state.registry.model(&model)?, &request.values)?;
        let created = match scope.environment.create(&model, vec![values]).await {
            Ok(created) => created,
            Err(error) => {
                let payload = JsonValue::Object(request.values);
                return Err(ApprovalRequester::answer(&state, &scope, error, None, payload).await);
            }
        };
        AuditRecorder::record(
            &mut scope.environment,
            &model,
            created.ids(),
            "create",
            None,
            JsonValue::Object(request.values),
        )
        .await?;
        scope.commit().await?;
        Ok(Json(json!({ "id": created.ids()[0] })))
    }

    pub async fn write(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<WriteRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let values = ValuesReader::read(state.registry.model(&model)?, &request.values)?;
        let written_fields: Vec<&str> = values.field_names().collect();
        let records = scope.environment.browse(&model, request.ids.clone());
        let previous = records
            .read(&mut scope.environment, &written_fields)
            .await?;
        let activated =
            LanguageActivation::activated_by(&mut scope.environment, &model, &request.ids, &values)
                .await?;
        if let Err(error) = records.write(&mut scope.environment, values.clone()).await {
            let payload = JsonValue::Object(request.values);
            return Err(ApprovalRequester::answer(&state, &scope, error, None, payload).await);
        }
        LanguageActivation::load_terms(&mut scope.environment, &state, &activated).await?;
        AuditRecorder::record_changes(&mut scope.environment, &model, &previous, &values).await?;
        scope.commit().await?;
        Ok(Json(json!({ "ok": true })))
    }

    pub async fn unlink(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<IdsRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let records = scope.environment.browse(&model, request.ids.clone());
        if let Err(error) = records.unlink(&mut scope.environment).await {
            return Err(
                ApprovalRequester::answer(&state, &scope, error, None, JsonValue::Null).await,
            );
        }
        AuditRecorder::record(
            &mut scope.environment,
            &model,
            &request.ids,
            "unlink",
            None,
            JsonValue::Null,
        )
        .await?;
        scope.commit().await?;
        Ok(Json(json!({ "ok": true })))
    }

    /// Reads records to export: the user needs `export` on every record
    /// besides `read`; hidden fields are left out.
    pub async fn export(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<ExportRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let schema = state.registry.model(&model)?;
        scope
            .environment
            .ensure_operation(&model, Operation::EXPORT, &request.ids)
            .await?;
        let fields: Vec<&str> = request.fields.iter().map(String::as_str).collect();
        let records = scope
            .environment
            .browse(&model, request.ids.clone())
            .read(&mut scope.environment, &fields)
            .await?;
        let records = RecordSerializer::serialize(&mut scope.environment, schema, &records).await?;
        AuditRecorder::record(
            &mut scope.environment,
            &model,
            &request.ids,
            "call",
            Some(Operation::EXPORT),
            json!({ "fields": request.fields }),
        )
        .await?;
        scope.commit().await?;
        Ok(Json(json!({ "records": records })))
    }

    /// Creates records from imported rows: the user needs `import` and `create`.
    pub async fn import(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<ImportRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let schema = state.registry.model(&model)?;
        scope.ensure(&model, Operation::IMPORT).await?;
        let rows = request
            .rows
            .iter()
            .map(|row| ValuesReader::read(schema, row))
            .collect::<Result<Vec<_>, _>>()?;
        let created = scope
            .environment
            .create(&model, rows)
            .await
            .map_err(|error| {
                ApiError::from(error).localized(&state.translations, &scope.user.lang)
            })?;
        AuditRecorder::record(
            &mut scope.environment,
            &model,
            created.ids(),
            "create",
            Some(Operation::IMPORT),
            JsonValue::Array(request.rows.into_iter().map(JsonValue::Object).collect()),
        )
        .await?;
        scope.commit().await?;
        Ok(Json(json!({ "ids": created.ids() })))
    }

    pub async fn name_search(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<NameSearchRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let limit = request
            .limit
            .unwrap_or(NameSearchRequest::DEFAULT_LIMIT)
            .min(NameSearchRequest::DEFAULT_LIMIT * 10);
        let found = scope
            .environment
            .name_search(&model, &request.query, limit)
            .await?;
        let results: Vec<JsonValue> = found
            .into_iter()
            .map(|(id, name)| json!([id, name]))
            .collect();
        scope.commit().await?;
        Ok(Json(json!({ "results": results })))
    }

    pub async fn call(
        State(state): State<ServerState>,
        Path((model, method)): Path<(String, String)>,
        headers: HeaderMap,
        Json(request): Json<CallRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let chain = state.registry.method(&model, &method)?;
        if chain.exposure == MethodExposure::Private {
            return Err(ApiError::not_found(format!(
                "`{model}.{method}` is not exposed"
            )));
        }
        let changes = chain.exposure == MethodExposure::Write;
        let records = scope.environment.browse(&model, request.ids.clone());
        let result = match records
            .call(&mut scope.environment, &method, request.arguments.clone())
            .await
        {
            Ok(result) => result,
            Err(error) => {
                return Err(ApprovalRequester::answer(
                    &state,
                    &scope,
                    error,
                    Some(&method),
                    request.arguments,
                )
                .await);
            }
        };
        if changes {
            AuditRecorder::record(
                &mut scope.environment,
                &model,
                &request.ids,
                "call",
                Some(&method),
                request.arguments,
            )
            .await?;
        }
        scope.commit().await?;
        Ok(Json(json!({ "result": result })))
    }
}
