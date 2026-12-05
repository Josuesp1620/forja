use chrono::Utc;
use crisol_core::{FieldKind, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use sqlx::Row;

use crate::{PermissionSubject, SecurityError, UserContext};

/// Loads the permission subject of a user in one query: roles through
/// `implied_ids`, teams and the permission generation.
pub struct SubjectLoader;

impl SubjectLoader {
    pub async fn load(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<PermissionSubject, SecurityError> {
        let today = Utc::now().date_naive();
        let mut parameters = SqlParameters::new();
        let user_id = parameters.push_value(&FieldKind::Integer, &Value::Integer(user.user_id))?;
        let sql = format!(
            "WITH RECURSIVE granted(id) AS ( \
                 SELECT \"gid\" FROM \"res_groups_users_rel\" WHERE \"uid\" = {user_id} \
                 UNION SELECT i.\"hid\" FROM \"res_groups_implied_rel\" i JOIN granted g ON i.\"gid\" = g.id) \
             SELECT ARRAY(SELECT id FROM granted ORDER BY id), \
                    ARRAY(SELECT DISTINCT m.\"user_id\" FROM \"crisol_team\" t JOIN \"crisol_team_member_rel\" m ON m.\"team_id\" = t.\"id\" \
                          WHERE t.\"active\" AND (t.\"leader_id\" = {user_id} OR t.\"id\" IN \
                                (SELECT \"team_id\" FROM \"crisol_team_member_rel\" WHERE \"user_id\" = {user_id})) ORDER BY 1), \
                    COALESCE((SELECT max(\"generation\") FROM \"crisol_permission_state\"), 0), \
                    (SELECT \"partner_id\" FROM \"res_users\" WHERE \"id\" = {user_id})"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows.first().ok_or(SecurityError::NotAuthenticated)?;
        let with_user = |mut ids: Vec<i64>| {
            if !ids.contains(&user.user_id) {
                ids.insert(0, user.user_id);
            }
            ids
        };
        Ok(PermissionSubject {
            user_id: user.user_id,
            partner_id: row.try_get(3)?,
            company_id: user.company_id,
            company_ids: user.company_ids.clone(),
            group_ids: row.try_get(0)?,
            team_user_ids: with_user(row.try_get(1)?),
            language: user.lang.clone(),
            today,
            generation: row.try_get(2)?,
        })
    }
}
