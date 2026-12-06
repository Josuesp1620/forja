use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use crisol_loader::ViewArchService;
use crisol_orm::Operation;
use crisol_views::XmlElement;
use serde_json::{Value as JsonValue, json};

use crate::request_scope::RequestScope;
use crate::serialization::{
    ActionReferences, ArchAccessFilter, ArchJsonConverter, DefaultViewBuilder, FieldLabels,
    FieldMetadata, ViewLocator,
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
        scope.ensure(&model, Operation::READ).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let field_access = scope.environment.field_access(&model).await?;
        scope.environment.enter_sudo();
        let labels = FieldLabels::load(&mut scope.environment, schema).await;
        scope.environment.leave_sudo();
        let body = FieldMetadata::describe(schema, &labels?, field_access.as_deref());
        scope.commit().await?;
        Ok(Json(body))
    }

    pub async fn view(
        State(state): State<ServerState>,
        Path((model, view_type)): Path<(String, String)>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        scope.ensure(&model, Operation::READ).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        scope.environment.enter_sudo();
        let located = Self::locate(&mut scope, &model, &view_type).await;
        scope.environment.leave_sudo();
        let (xml_id, mut arch) = match located? {
            Some((xml_id, arch)) => (JsonValue::String(xml_id), arch),
            None => (
                JsonValue::Null,
                DefaultViewBuilder::build(schema, &view_type),
            ),
        };
        ArchAccessFilter::apply(&mut scope, &model, &mut arch).await?;
        ActionReferences::resolve(&mut scope, &mut arch).await?;
        let body = json!({ "xml_id": xml_id, "arch": ArchJsonConverter::convert(&arch) });
        scope.commit().await?;
        Ok(Json(body))
    }

    /// The primary view of a type with its extensions, read as the superuser.
    async fn locate(
        scope: &mut RequestScope,
        model: &str,
        view_type: &str,
    ) -> Result<Option<(String, XmlElement)>, ApiError> {
        match ViewLocator::primary(&mut scope.environment, model, view_type).await? {
            Some(xml_id) => {
                let arch = ViewArchService::resolve(&mut scope.environment, &xml_id).await?;
                Ok(Some((xml_id, arch)))
            }
            None => Ok(None),
        }
    }
}
