use crisol_core::FieldKind;

use sqlx::Row;

use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

/// The automatic multi-company record rule: records of the allowed companies,
/// or shared records without company. Always an indexable condition.
pub struct CompanyRule;

impl CompanyRule {
    pub const ALIAS: &'static str = "r0";

    pub fn condition(
        schema: &ModelSchema,
        alias: &str,
        company_ids: &[i64],
        parameters: &mut SqlParameters,
    ) -> Result<Option<String>, OrmError> {
        let applies = !company_ids.is_empty()
            && schema.field(ModelSchema::COMPANY_ID).is_ok_and(|field| {
                matches!(field.kind, FieldKind::Many2one { .. }) && field.has_column()
            });
        if !applies {
            return Ok(None);
        }
        let column = SqlIdentifier::qualified(alias, ModelSchema::COMPANY_ID)?;
        let placeholder = parameters.push_ids(company_ids);
        Ok(Some(format!(
            "({column} IS NULL OR {column} = ANY({placeholder}))"
        )))
    }

    /// Fails when any of the records belongs to a company the user may not see.
    /// Costs one query, and only on models with `company_id` when companies are set.
    pub async fn ensure_allowed(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        if ids.is_empty() {
            return Ok(());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut parameters = SqlParameters::new();
        let Some(rule) = Self::condition(
            schema,
            Self::ALIAS,
            environment.company_ids(),
            &mut parameters,
        )?
        else {
            return Ok(());
        };
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "SELECT {alias}.\"id\" FROM {} {alias} WHERE {alias}.\"id\" = ANY({placeholder}) AND NOT {rule}",
            SqlIdentifier::quote(&schema.table)?,
            alias = Self::ALIAS
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        if rows.is_empty() {
            return Ok(());
        }
        let denied = rows
            .iter()
            .map(|row| row.try_get::<i64, _>(0))
            .collect::<Result<Vec<_>, _>>()?;
        Err(OrmError::AccessDenied {
            model: model.to_owned(),
            ids: denied,
        })
    }
}
