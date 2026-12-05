use std::collections::HashMap;

use forja_core::{Domain, DomainParser, FieldValues, Value};
use forja_orm::{Environment, SearchOptions};
use serde_json::json;

use crate::{ExternalIdentifier, LoaderError};

/// Reads and writes `ir.model.data`.
pub struct ExternalIdentifierStore;

impl ExternalIdentifierStore {
    pub const MODEL: &'static str = "ir.model.data";

    /// `(model, record id, noupdate)` of an identifier, if it exists.
    pub async fn lookup(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
    ) -> Result<Option<(String, i64, bool)>, LoaderError> {
        let domain = DomainParser::parse(&json!([
            ["module", "=", identifier.module],
            ["name", "=", identifier.name]
        ]))?;
        let rows = environment
            .search_read(
                Self::MODEL,
                &domain,
                &["model", "res_id", "noupdate"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        Ok(rows.first().and_then(|row| {
            let model = row.get("model").and_then(Value::as_text)?.to_owned();
            let record_id = row.get("res_id").and_then(Value::as_integer)?;
            let noupdate = row.get("noupdate") == Some(&Value::Boolean(true));
            Some((model, record_id, noupdate))
        }))
    }

    pub async fn record_id(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
    ) -> Result<i64, LoaderError> {
        Self::lookup(environment, identifier)
            .await?
            .map(|(_, record_id, _)| record_id)
            .ok_or_else(|| LoaderError::UnknownExternalIdentifier(identifier.to_string()))
    }

    pub async fn register(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
        model: &str,
        record_id: i64,
        noupdate: bool,
    ) -> Result<(), LoaderError> {
        let values = FieldValues::new()
            .with("module", identifier.module.as_str())
            .with("name", identifier.name.as_str())
            .with("model", model)
            .with("res_id", record_id)
            .with("noupdate", noupdate);
        environment.create(Self::MODEL, vec![values]).await?;
        Ok(())
    }

    /// Identifiers of the given records of one model, as `module.name`.
    pub async fn names_of(
        environment: &mut Environment,
        model: &str,
        record_ids: &[i64],
    ) -> Result<HashMap<i64, String>, LoaderError> {
        let domain =
            Domain::condition("model", forja_core::DomainOperator::Equal, json!(model)).and(
                Domain::condition("res_id", forja_core::DomainOperator::In, json!(record_ids)),
            );
        let rows = environment
            .search_read(
                Self::MODEL,
                &domain,
                &["module", "name", "res_id"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                let module = row.get("module").and_then(Value::as_text)?;
                let name = row.get("name").and_then(Value::as_text)?;
                Some((
                    row.get("res_id").and_then(Value::as_integer)?,
                    format!("{module}.{name}"),
                ))
            })
            .collect())
    }
}
