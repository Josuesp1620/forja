use crisol_core::{Domain, DomainOperator, FieldKind};
use sqlx::Row;

use super::{CompanyRule, HierarchyResolver};
use crate::sql::{DomainCompiler, OrderClause, SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, OrmError, SearchOptions};

/// Runs searches: one SELECT of ids with the domain and the company rule.
pub struct SearchExecutor;

impl SearchExecutor {
    pub const ALIAS: &'static str = "t0";
    pub const ACTIVE_FIELD: &'static str = "active";

    pub async fn search(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        options: &SearchOptions,
    ) -> Result<Vec<i64>, OrmError> {
        let domain = &HierarchyResolver::resolve(environment, model, domain).await?;
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut parameters = SqlParameters::new();
        let condition = Self::condition(
            environment,
            model,
            domain,
            options.include_archived,
            &mut parameters,
        )?;
        let language = environment.language().to_owned();
        let mut order_clause = OrderClause::new(&registry, &mut parameters, &language);
        let order = order_clause.compile(
            schema,
            Self::ALIAS,
            options.order.as_deref().unwrap_or(&schema.order),
        )?;
        let joins = order_clause.joins();
        let mut sql = format!(
            "SELECT {}.\"id\" FROM {} {}{joins} WHERE {condition} ORDER BY {order}",
            Self::ALIAS,
            SqlIdentifier::quote(&schema.table)?,
            Self::ALIAS
        );
        if let Some(limit) = options.limit {
            sql.push_str(&format!(
                " LIMIT {}",
                parameters.push_value(&crisol_core::FieldKind::Integer, &limit.into())?
            ));
        }
        if let Some(offset) = options.offset {
            sql.push_str(&format!(
                " OFFSET {}",
                parameters.push_value(&crisol_core::FieldKind::Integer, &offset.into())?
            ));
        }
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<i64, _>(0).map_err(OrmError::from))
            .collect()
    }

    pub async fn count(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        include_archived: bool,
    ) -> Result<i64, OrmError> {
        let domain = &HierarchyResolver::resolve(environment, model, domain).await?;
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut parameters = SqlParameters::new();
        let condition = Self::condition(
            environment,
            model,
            domain,
            include_archived,
            &mut parameters,
        )?;
        let sql = format!(
            "SELECT count(*) FROM {} {} WHERE {condition}",
            SqlIdentifier::quote(&schema.table)?,
            Self::ALIAS
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        Ok(rows[0].try_get::<i64, _>(0)?)
    }

    pub(crate) fn condition(
        environment: &Environment,
        model: &str,
        domain: &Domain,
        include_archived: bool,
        parameters: &mut SqlParameters,
    ) -> Result<String, OrmError> {
        let registry = environment.registry();
        let schema = registry.model(model)?;
        let hides_archived = !include_archived
            && !domain.mentions(Self::ACTIVE_FIELD)
            && schema
                .field(Self::ACTIVE_FIELD)
                .is_ok_and(|field| field.kind == FieldKind::Boolean);
        let domain = &if hides_archived {
            domain.clone().and(Domain::condition(
                Self::ACTIVE_FIELD,
                DomainOperator::Equal,
                true.into(),
            ))
        } else {
            domain.clone()
        };
        let mut condition = DomainCompiler::new(registry, parameters, environment.language())
            .compile(schema, Self::ALIAS, domain)?;
        if let Some(rule) =
            CompanyRule::condition(schema, Self::ALIAS, environment.company_ids(), parameters)?
        {
            condition = format!("{condition} AND {rule}");
        }
        Ok(condition)
    }
}
