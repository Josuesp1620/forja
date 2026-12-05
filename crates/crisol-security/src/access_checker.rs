use crisol_core::{FieldKind, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use sqlx::Row;

use crate::{Permission, SecurityError, UserContext};

/// Model-level permissions from `ir.model.access`: a user may do something
/// when any rule for their groups (or for everyone) allows it.
pub struct AccessChecker;

impl AccessChecker {
    pub async fn allows(
        environment: &mut Environment,
        user: &UserContext,
        model: &str,
        permission: Permission,
    ) -> Result<bool, SecurityError> {
        let mut parameters = SqlParameters::new();
        let model_parameter = parameters.push_value(&FieldKind::Char, &Value::from(model))?;
        let groups = parameters.push_ids(&user.group_ids);
        let sql = format!(
            "SELECT COALESCE(bool_or({}), FALSE) FROM ir_model_access \
             WHERE model = {model_parameter} AND (group_id IS NULL OR group_id = ANY({groups}))",
            permission.column()
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        Ok(rows
            .first()
            .map(|row| row.try_get::<bool, _>(0))
            .transpose()?
            .unwrap_or(false))
    }

    pub async fn ensure(
        environment: &mut Environment,
        user: &UserContext,
        model: &str,
        permission: Permission,
    ) -> Result<(), SecurityError> {
        if Self::allows(environment, user, model, permission).await? {
            Ok(())
        } else {
            Err(SecurityError::AccessDenied {
                model: model.to_owned(),
                permission,
            })
        }
    }
}
