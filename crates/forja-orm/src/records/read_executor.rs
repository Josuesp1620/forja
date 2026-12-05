use std::collections::HashMap;

use forja_core::{FieldDefinition, FieldKind, FieldValues, Value};
use sqlx::Row;

use super::CompanyRule;
use crate::sql::{RowDecoder, SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

/// Reads records: one SELECT for the columns plus one per x2many field.
/// Only requested fields are loaded; there is no implicit prefetch.
pub struct ReadExecutor;

impl ReadExecutor {
    /// Reads with the company rule applied, as the public API does.
    pub async fn read(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        field_names: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        CompanyRule::ensure_allowed(environment, model, ids).await?;
        Self::read_unchecked(environment, model, ids, field_names).await
    }

    /// Reads without record rules, for the ORM's own recomputations.
    pub async fn read_unchecked(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        field_names: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let fields: Vec<&FieldDefinition> = if field_names.is_empty() {
            schema.fields().iter().collect()
        } else {
            field_names
                .iter()
                .map(|name| schema.field(name))
                .collect::<Result<_, _>>()?
        };
        let columns: Vec<&FieldDefinition> = fields
            .iter()
            .copied()
            .filter(|field| field.has_column() && field.name != ModelSchema::ID)
            .collect();
        let mut records = Self::read_columns(environment, schema, ids, &columns).await?;
        for field in fields.iter().filter(|field| !field.has_column()) {
            Self::read_relation(environment, field, ids, &mut records).await?;
        }
        let missing: Vec<i64> = ids
            .iter()
            .copied()
            .filter(|id| !records.contains_key(id))
            .collect();
        if !missing.is_empty() {
            return Err(OrmError::MissingRecords {
                model: model.to_owned(),
                ids: missing,
            });
        }
        Ok(ids
            .iter()
            .filter_map(|id| records.get(id).cloned())
            .collect())
    }

    async fn read_columns(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        columns: &[&FieldDefinition],
    ) -> Result<HashMap<i64, FieldValues>, OrmError> {
        let mut selected = vec!["\"id\"".to_owned()];
        for field in columns {
            selected.push(SqlIdentifier::quote(&field.name)?);
        }
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "SELECT {} FROM {} WHERE \"id\" = ANY({placeholder})",
            selected.join(", "),
            SqlIdentifier::quote(&schema.table)?
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let language = environment.language();
        let mut records = HashMap::with_capacity(rows.len());
        for row in &rows {
            let id: i64 = row.try_get(0)?;
            let mut record = FieldValues::new().with(ModelSchema::ID, id);
            for (position, field) in columns.iter().enumerate() {
                record.insert(
                    &field.name,
                    RowDecoder::decode_field(row, position + 1, field, language)?,
                );
            }
            records.insert(id, record);
        }
        Ok(records)
    }

    async fn read_relation(
        environment: &mut Environment,
        field: &FieldDefinition,
        ids: &[i64],
        records: &mut HashMap<i64, FieldValues>,
    ) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(ids);
        let sql = match &field.kind {
            FieldKind::One2many { comodel, inverse } => {
                let registry = environment.registry().clone();
                let target = registry.model(comodel)?;
                let inverse = SqlIdentifier::quote(inverse)?;
                format!(
                    "SELECT {inverse}, \"id\" FROM {} WHERE {inverse} = ANY({placeholder}) ORDER BY \"id\"",
                    SqlIdentifier::quote(&target.table)?
                )
            }
            FieldKind::Many2many {
                relation,
                column,
                comodel_column,
                ..
            } => {
                let column = SqlIdentifier::quote(column)?;
                let comodel_column = SqlIdentifier::quote(comodel_column)?;
                format!(
                    "SELECT {column}, {comodel_column} FROM {} WHERE {column} = ANY({placeholder}) ORDER BY {comodel_column}",
                    SqlIdentifier::quote(relation)?
                )
            }
            _ => return Ok(()),
        };
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut related: HashMap<i64, Vec<i64>> = HashMap::new();
        for row in &rows {
            related
                .entry(row.try_get(0)?)
                .or_default()
                .push(row.try_get(1)?);
        }
        for (id, record) in records.iter_mut() {
            record.insert(
                &field.name,
                Value::Ids(related.remove(id).unwrap_or_default()),
            );
        }
        Ok(())
    }
}
