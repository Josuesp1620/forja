use crisol_core::{DomainParser, Value};
use crisol_loader::ExternalIdentifierStore;
use crisol_orm::{Environment, SearchOptions};
use crisol_views::XmlDocumentParser;
use serde_json::json;

use crate::ApiError;

/// Finds the primary view of a type for a model: no `inherit_id`, the
/// lowest priority, root element matching the type.
pub struct ViewLocator;

impl ViewLocator {
    pub const VIEW_MODEL: &'static str = "ir.ui.view";
    pub const VIEW_TYPES: [&'static str; 4] = ["list", "form", "kanban", "search"];

    pub async fn primary(
        environment: &mut Environment,
        model: &str,
        view_type: &str,
    ) -> Result<Option<String>, ApiError> {
        if !Self::VIEW_TYPES.contains(&view_type) {
            return Err(ApiError::not_found(format!(
                "unknown view type `{view_type}`"
            )));
        }
        let domain =
            DomainParser::parse(&json!([["model", "=", model], ["inherit_id", "=", false]]))?;
        let views = environment
            .search_read(
                Self::VIEW_MODEL,
                &domain,
                &["arch_db"],
                &SearchOptions::new().order("priority, id"),
            )
            .await?;
        let matching = views.iter().find_map(|view| {
            let arch = view.get("arch_db").and_then(Value::as_text)?;
            let root = XmlDocumentParser::parse(arch).ok()?;
            (root.name == view_type)
                .then(|| view.get("id").and_then(Value::as_integer))
                .flatten()
        });
        let Some(view_id) = matching else {
            return Ok(None);
        };
        let names =
            ExternalIdentifierStore::names_of(environment, Self::VIEW_MODEL, &[view_id]).await?;
        Ok(names.get(&view_id).cloned())
    }
}
