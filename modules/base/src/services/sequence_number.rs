use crisol_core::FieldKind;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError};
use sqlx::Row;

/// Takes the next number of an `ir.sequence` with one UPDATE that locks the
/// sequence row only until the transaction ends. Call it when a document is
/// confirmed, never for drafts, so the lock stays short.
pub struct SequenceNumber;

impl SequenceNumber {
    pub async fn next(environment: &mut Environment, code: &str) -> Result<String, OrmError> {
        let mut parameters = SqlParameters::new();
        let code_parameter = parameters.push_value(&FieldKind::Char, &code.into())?;
        let companies = parameters.push_ids(environment.company_ids());
        let sql = format!(
            "UPDATE ir_sequence s SET number_next = s.number_next + 1 \
             FROM (SELECT id FROM ir_sequence WHERE code = {code_parameter} \
                   AND (company_id IS NULL OR company_id = ANY({companies})) \
                   ORDER BY company_id NULLS LAST, id LIMIT 1 FOR UPDATE) chosen \
             WHERE s.id = chosen.id RETURNING s.prefix, s.padding, s.number_next - 1"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows.first().ok_or_else(|| {
            OrmError::Core(crisol_core::CrisolError::Validation(format!(
                "no sequence with code `{code}`"
            )))
        })?;
        let prefix: Option<String> = row.try_get(0)?;
        let padding: i64 = row.try_get(1)?;
        let number: i64 = row.try_get(2)?;
        let width = usize::try_from(padding).unwrap_or_default();
        Ok(format!("{}{number:0width$}", prefix.unwrap_or_default()))
    }
}
