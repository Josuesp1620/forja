use std::collections::{BTreeSet, HashMap};

use forja_core::{FieldKind, FieldValues, ForjaError, Value};

use super::{
    ChangePropagator, CompanyRule, ConstraintChecker, CreateExecutor, ValuesNormalizer,
    ValuesValidator,
};
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement, TranslatedText};
use crate::{Environment, ModelSchema, OrmError};

/// Writes the same values on many records: one UPDATE for the columns, then
/// many2many replacement, new one2many children and change propagation.
pub struct WriteExecutor;

impl WriteExecutor {
    pub async fn write(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        mut values: FieldValues,
    ) -> Result<(), OrmError> {
        if ids.is_empty() || values.is_empty() {
            return Ok(());
        }
        CompanyRule::ensure_allowed(environment, model, ids).await?;
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        ValuesValidator::check_writable(schema, &values)?;
        ValuesNormalizer::new()
            .normalize(environment, schema, &mut values)
            .await?;
        let changed: BTreeSet<String> = values.field_names().map(str::to_owned).collect();
        let mut previous_parents = HashMap::new();
        for trigger in registry.aggregate_triggers(model) {
            if values.contains(&trigger.inverse_field) {
                let parents = ChangePropagator::current_parents(
                    environment,
                    model,
                    &trigger.inverse_field,
                    ids,
                )
                .await?;
                previous_parents.insert(trigger.inverse_field.clone(), parents);
            }
        }
        let mut relations = Vec::new();
        for field in schema.fields().iter().filter(|field| !field.has_column()) {
            if let Some(value) = values.remove(&field.name) {
                relations.push((field.name.clone(), value));
            }
        }
        Self::update_columns(environment, schema, ids, &values).await?;
        for (field_name, value) in relations {
            Self::write_relation(environment, schema, ids, &field_name, value).await?;
        }
        ChangePropagator::propagate(
            environment,
            model,
            ids,
            changed.clone(),
            previous_parents,
            true,
        )
        .await?;
        ConstraintChecker::check(environment, model, ids, Some(&changed)).await
    }

    async fn update_columns(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        values: &FieldValues,
    ) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let mut assignments = Vec::with_capacity(values.len() + 2);
        let language = environment.language().to_owned();
        for (field_name, value) in values.iter() {
            let field = schema.field(field_name)?;
            let column = SqlIdentifier::quote(field_name)?;
            if field.translate {
                assignments.push(TranslatedText::assignment(
                    &column,
                    value,
                    &language,
                    &mut parameters,
                ));
                continue;
            }
            assignments.push(format!(
                "{column} = {}",
                parameters.push_value(&field.kind, value)?
            ));
        }
        assignments.push("\"write_date\" = now()".to_owned());
        let user = environment
            .user_id()
            .map(Value::Integer)
            .unwrap_or(Value::Null);
        assignments.push(format!(
            "\"write_uid\" = {}",
            parameters.push_value(&FieldKind::Integer, &user)?
        ));
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "UPDATE {} SET {} WHERE \"id\" = ANY({placeholder})",
            SqlIdentifier::quote(&schema.table)?,
            assignments.join(", ")
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    async fn write_relation(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        field_name: &str,
        value: Value,
    ) -> Result<(), OrmError> {
        let field = schema.field(field_name)?;
        match (&field.kind, value) {
            (
                FieldKind::Many2many {
                    relation,
                    column,
                    comodel_column,
                    ..
                },
                Value::Ids(linked),
            ) => {
                let relation = SqlIdentifier::quote(relation)?;
                let column = SqlIdentifier::quote(column)?;
                let comodel_column = SqlIdentifier::quote(comodel_column)?;
                let mut parameters = SqlParameters::new();
                let placeholder = parameters.push_ids(ids);
                let delete = format!("DELETE FROM {relation} WHERE {column} = ANY({placeholder})");
                environment
                    .execute(SqlStatement::new(delete, parameters))
                    .await?;
                let owners: Vec<i64> = ids
                    .iter()
                    .flat_map(|id| std::iter::repeat_n(*id, linked.len()))
                    .collect();
                let targets: Vec<i64> = ids.iter().flat_map(|_| linked.iter().copied()).collect();
                let mut parameters = SqlParameters::new();
                let owners = parameters.push_ids(&owners);
                let targets = parameters.push_ids(&targets);
                let insert = format!(
                    "INSERT INTO {relation} ({column}, {comodel_column}) SELECT * FROM unnest({owners}, {targets})"
                );
                environment
                    .execute(SqlStatement::new(insert, parameters))
                    .await?;
            }
            (FieldKind::One2many { comodel, inverse }, Value::Children(children)) => {
                let rows = ids
                    .iter()
                    .flat_map(|id| {
                        children
                            .iter()
                            .map(move |child| child.clone().with(inverse, *id))
                    })
                    .collect();
                CreateExecutor::create(environment, comodel, rows).await?;
            }
            (_, other) => {
                return Err(ForjaError::Validation(format!(
                    "`{}.{field_name}` cannot be set from {other:?}",
                    schema.name
                ))
                .into());
            }
        }
        Ok(())
    }
}
