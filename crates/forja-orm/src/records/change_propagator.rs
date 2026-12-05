use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::future::Future;
use std::pin::Pin;

use sqlx::Row;

use super::{AggregateRefresher, SameRecordRecomputer};
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{AggregateTrigger, Environment, OrmError};

/// After a change, recomputes what depends on it, explicitly and set-based:
/// same-record fields first, then the parents' aggregates, then whatever
/// depends on those aggregates. Every step is declared in the registry.
pub struct ChangePropagator;

impl ChangePropagator {
    /// `previous_parents`: parent ids per inverse field, read before the change
    /// (records moved to another parent, or deleted).
    pub fn propagate<'a>(
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        changed: BTreeSet<String>,
        previous_parents: HashMap<String, Vec<i64>>,
        recompute_same_record: bool,
    ) -> Pin<Box<dyn Future<Output = Result<(), OrmError>> + Send + 'a>> {
        Box::pin(async move {
            let mut changed = changed;
            if recompute_same_record {
                changed.extend(
                    SameRecordRecomputer::recompute(environment, model, ids, &changed).await?,
                );
            }
            let registry = environment.registry().clone();
            let mut groups: BTreeMap<(&str, &str), Vec<&AggregateTrigger>> = BTreeMap::new();
            for trigger in registry
                .aggregate_triggers(model)
                .iter()
                .filter(|trigger| trigger.is_affected_by(&changed))
            {
                groups
                    .entry((&trigger.parent_model, &trigger.inverse_field))
                    .or_default()
                    .push(trigger);
            }
            for ((parent_model, inverse_field), triggers) in groups {
                let mut parents: BTreeSet<i64> =
                    Self::current_parents(environment, model, inverse_field, ids)
                        .await?
                        .into_iter()
                        .collect();
                parents.extend(
                    previous_parents
                        .get(inverse_field)
                        .into_iter()
                        .flatten()
                        .copied(),
                );
                let parents: Vec<i64> = parents.into_iter().collect();
                AggregateRefresher::refresh(environment, &triggers, &parents).await?;
                let parent_changed = triggers
                    .iter()
                    .map(|trigger| trigger.parent_field.clone())
                    .collect();
                Self::propagate(
                    environment,
                    parent_model,
                    &parents,
                    parent_changed,
                    HashMap::new(),
                    true,
                )
                .await?;
            }
            Ok(())
        })
    }

    /// Distinct values of a many2one column for the given records.
    pub async fn current_parents(
        environment: &mut Environment,
        model: &str,
        inverse_field: &str,
        ids: &[i64],
    ) -> Result<Vec<i64>, OrmError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let column = SqlIdentifier::quote(inverse_field)?;
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "SELECT DISTINCT {column} FROM {} WHERE \"id\" = ANY({placeholder}) AND {column} IS NOT NULL",
            SqlIdentifier::quote(&schema.table)?
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<i64, _>(0).map_err(OrmError::from))
            .collect()
    }
}
