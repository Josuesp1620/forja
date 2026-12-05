use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError, RecordSet};

/// Logs devices out: the sessions they stand for are deleted, and the
/// devices and their log are marked revoked, in one statement.
pub struct DeviceRevocation;

impl DeviceRevocation {
    /// Characters of the session token hash that name a device.
    pub const IDENTIFIER_LENGTH: i64 = 32;

    pub async fn revoke(
        environment: &mut Environment,
        devices: &RecordSet,
    ) -> Result<(), OrmError> {
        if devices.is_empty() {
            return Ok(());
        }
        let mut parameters = SqlParameters::new();
        let ids = parameters.push_ids(devices.ids());
        let length = parameters.push_value(
            &FieldKind::Integer,
            &Value::Integer(Self::IDENTIFIER_LENGTH),
        )?;
        let sql = format!(
            "WITH chosen AS (SELECT session_identifier FROM res_device WHERE id = ANY({ids})), \
             sessions AS (DELETE FROM auth_session WHERE left(token_hash, {length}::int) IN \
                 (SELECT session_identifier FROM chosen)), \
             devices AS (UPDATE res_device SET revoked = true, write_date = now() \
                 WHERE id = ANY({ids})) \
             UPDATE res_device_log SET revoked = true, write_date = now() \
             WHERE session_identifier IN (SELECT session_identifier FROM chosen)"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }
}
