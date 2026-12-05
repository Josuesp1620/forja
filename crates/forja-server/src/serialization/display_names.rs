use std::collections::HashMap;

use forja_core::{Domain, DomainOperator, Value};
use forja_orm::{Environment, ModelSchema, OrmError, SearchOptions};
use serde_json::json;

/// Display names of records (`name`, or `Model #id` when there is none),
/// read in one query per model. Archived records keep their name.
pub struct DisplayNames;

impl DisplayNames {
    pub const NAME_FIELD: &'static str = "name";

    pub async fn resolve(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<HashMap<i64, String>, OrmError> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        if !schema.has_field(Self::NAME_FIELD) {
            return Ok(ids
                .iter()
                .map(|id| (*id, format!("{} #{id}", schema.description)))
                .collect());
        }
        let domain = Domain::condition(ModelSchema::ID, DomainOperator::In, json!(ids));
        let rows = environment
            .search_read(
                model,
                &domain,
                &[Self::NAME_FIELD],
                &SearchOptions::new().include_archived(),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                let id = row.get(ModelSchema::ID).and_then(Value::as_integer)?;
                let name = row
                    .get(Self::NAME_FIELD)
                    .and_then(Value::as_text)
                    .unwrap_or_default();
                Some((id, name.to_owned()))
            })
            .collect())
    }
}
