use std::sync::Arc;

use sqlx::Row;

use super::AccessRule;
use crate::records::CompanyRule;
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, OrmError};

/// Checks that records may go through some operations: the multi-company
/// rule always, and the access policy's rules when the environment enforces
/// them. Both are one query; nothing runs when no rule restricts records.
pub struct RecordGuard;

impl RecordGuard {
    pub const ALIAS: &'static str = "r0";

    /// The rules of the operations, failing on one the user may not do at
    /// all. Empty when the environment does not enforce access.
    pub async fn rules(
        environment: &mut Environment,
        model: &str,
        operations: &[&str],
    ) -> Result<Vec<Arc<AccessRule>>, OrmError> {
        let mut rules = Vec::with_capacity(operations.len());
        for operation in operations {
            if let Some(rule) = environment.access_rule(model, operation).await? {
                if !rule.allowed {
                    return Err(OrmError::OperationDenied {
                        model: model.to_owned(),
                        operation: (*operation).to_owned(),
                    });
                }
                rules.push(rule);
            }
        }
        Ok(rules)
    }

    /// Fails unless every record passes the company rule and the rules.
    pub async fn ensure(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        rules: &[Arc<AccessRule>],
    ) -> Result<(), OrmError> {
        if ids.is_empty() {
            return Ok(());
        }
        let denied = Self::outside(environment, model, ids, rules, true, false).await?;
        if denied.is_empty() {
            return Ok(());
        }
        Self::refuse(environment, model, rules, denied).await
    }

    /// After a create or a write: fails unless the records still meet the
    /// rules (the company rule was checked before). No query when the rules
    /// hold for every record.
    pub async fn ensure_after(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        rules: &[Arc<AccessRule>],
    ) -> Result<(), OrmError> {
        if ids.is_empty() || rules.iter().all(|rule| rule.record_predicate().is_none()) {
            return Ok(());
        }
        let denied = Self::outside(environment, model, ids, rules, false, false).await?;
        if denied.is_empty() {
            return Ok(());
        }
        Self::refuse(environment, model, rules, denied).await
    }

    /// The records that fail the company rule or one of the rules (strict
    /// predicates, or the relaxed ones when `relaxed`).
    async fn outside(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        rules: &[Arc<AccessRule>],
        with_company_rule: bool,
        relaxed: bool,
    ) -> Result<Vec<i64>, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut parameters = SqlParameters::new();
        let mut conditions = Vec::new();
        if with_company_rule
            && let Some(company) = CompanyRule::condition(
                schema,
                Self::ALIAS,
                environment.company_ids(),
                &mut parameters,
            )?
        {
            conditions.push(company);
        }
        for rule in rules {
            let predicate = if relaxed {
                rule.relaxed.as_ref().or(rule.record_predicate())
            } else {
                rule.record_predicate()
            };
            if let Some(predicate) = predicate.filter(|predicate| !predicate.is_true()) {
                conditions.push(format!(
                    "COALESCE(({}), FALSE)",
                    parameters.append(predicate, Self::ALIAS)
                ));
            }
        }
        if conditions.is_empty() {
            return Ok(Vec::new());
        }
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "SELECT {alias}.\"id\" FROM {} {alias} WHERE {alias}.\"id\" = ANY({placeholder}) AND NOT ({})",
            SqlIdentifier::quote(&schema.table)?,
            conditions.join(" AND "),
            alias = Self::ALIAS
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<i64, _>(0).map_err(OrmError::from))
            .collect()
    }

    /// Decides between a plain refusal and an approval request for records
    /// that failed: an approval when they fail only conditions that ask for
    /// one, and nothing when an approver already accepted them.
    async fn refuse(
        environment: &mut Environment,
        model: &str,
        rules: &[Arc<AccessRule>],
        denied: Vec<i64>,
    ) -> Result<(), OrmError> {
        let refused = |ids: Vec<i64>| OrmError::AccessDenied {
            model: model.to_owned(),
            operation: rules
                .iter()
                .map(|rule| rule.operation.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            ids,
        };
        let Some(asking) = rules.iter().find(|rule| rule.relaxed.is_some()) else {
            return Err(refused(denied));
        };
        let hard = Self::outside(environment, model, &denied, rules, true, true).await?;
        if !hard.is_empty() {
            return Err(refused(hard));
        }
        let pending: Vec<i64> = denied
            .iter()
            .copied()
            .filter(|id| {
                !environment
                    .granted_approvals()
                    .iter()
                    .any(|approval| approval.covers(model, &asking.operation, *id))
            })
            .collect();
        if pending.is_empty() {
            return Ok(());
        }
        let condition_ids = Self::failed_conditions(environment, model, asking, &pending).await?;
        Err(OrmError::ApprovalRequired {
            model: model.to_owned(),
            operation: asking.operation.clone(),
            ids: pending,
            condition_ids,
        })
    }

    /// The approval conditions that some of the records do not meet.
    async fn failed_conditions(
        environment: &mut Environment,
        model: &str,
        rule: &AccessRule,
        ids: &[i64],
    ) -> Result<Vec<i64>, OrmError> {
        if rule.approval_conditions.is_empty() {
            return Ok(Vec::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut parameters = SqlParameters::new();
        let columns: Vec<String> = rule
            .approval_conditions
            .iter()
            .map(|condition| {
                format!(
                    "bool_and(COALESCE(({}), FALSE))",
                    parameters.append(&condition.predicate, Self::ALIAS)
                )
            })
            .collect();
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "SELECT {} FROM {} {alias} WHERE {alias}.\"id\" = ANY({placeholder})",
            columns.join(", "),
            SqlIdentifier::quote(&schema.table)?,
            alias = Self::ALIAS
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let Some(row) = rows.first() else {
            return Ok(Vec::new());
        };
        let mut failed = Vec::new();
        for (position, condition) in rule.approval_conditions.iter().enumerate() {
            if !row.try_get::<Option<bool>, _>(position)?.unwrap_or(false) {
                failed.push(condition.condition_id);
            }
        }
        Ok(failed)
    }
}
