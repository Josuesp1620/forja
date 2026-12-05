use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use crisol_loader::ViewArchService;
use crisol_security::Permission;
use serde_json::{Value as JsonValue, json};

use crate::request_scope::RequestScope;
use crate::serialization::{
    ArchJsonConverter, DefaultViewBuilder, FieldLabels, FieldMetadata, ViewLocator,
};
use crate::{ApiError, ServerState};

/// Field descriptions and resolved views of a model.
pub struct MetadataEndpoints;

impl MetadataEndpoints {
    pub async fn fields(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        scope.ensure(&model, Permission::Read).await?;
        let schema = state.registry.model(&model)?;
        let labels = FieldLabels::load(&mut scope.environment, schema).await?;
        let body = FieldMetadata::describe(schema, &labels);
        scope.commit().await?;
        Ok(Json(body))
    }

    pub async fn view(
        State(state): State<ServerState>,
        Path((model, view_type)): Path<(String, String)>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        scope.ensure(&model, Permission::Read).await?;
        let schema = state.registry.model(&model)?;
        let located = ViewLocator::primary(&mut scope.environment, &model, &view_type).await?;
        let (xml_id, arch) = match located {
            Some(xml_id) => {
                let arch = ViewArchService::resolve(&mut scope.environment, &xml_id).await?;
                (JsonValue::String(xml_id), arch)
            }
            None => (
                JsonValue::Null,
                DefaultViewBuilder::build(schema, &view_type),
            ),
        };
        let body = json!({ "xml_id": xml_id, "arch": ArchJsonConverter::convert(&arch) });
        scope.commit().await?;
        Ok(Json(body))
    }
}
