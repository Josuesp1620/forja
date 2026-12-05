use chrono::Utc;
use crisol_core::{FieldKind, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use sqlx::Row;

use crate::{PermissionSubject, SecurityError, UserContext};

/// Loads the permission subject of a user in one query: roles through
/// `implied_ids` and current delegations, delegators, teams and the
/// permission generation.
pub struct SubjectLoader;

impl SubjectLoader {
    pub async fn load(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<PermissionSubject, SecurityError> {
        let today = Utc::now().date_naive();
        let mut parameters = SqlParameters::new();
        let user_id = parameters.push_value(&FieldKind::Integer, &Value::Integer(user.user_id))?;
        let day = parameters.push_value(&FieldKind::Date, &Value::Date(today))?;
        let sql = format!(
            "WITH RECURSIVE delegations AS ( \
                 SELECT d.\"id\", d.\"delegator_id\", d.\"include_approvals\" FROM \"crisol_delegation\" d \
                 WHERE d.\"delegate_id\" = {user_id} AND d.\"active\" AND d.\"date_from\" <= {day} AND d.\"date_to\" >= {day}), \
             direct(gid) AS ( \
                 SELECT \"gid\" FROM \"res_groups_users_rel\" WHERE \"uid\" = {user_id} \
                 UNION SELECT r.\"gid\" FROM delegations d JOIN \"res_groups_users_rel\" r ON r.\"uid\" = d.\"delegator_id\" \
                 WHERE NOT EXISTS (SELECT 1 FROM \"crisol_delegation_group_rel\" x WHERE x.\"delegation_id\" = d.\"id\") \
                    OR r.\"gid\" IN (SELECT x.\"group_id\" FROM \"crisol_delegation_group_rel\" x WHERE x.\"delegation_id\" = d.\"id\")), \
             granted(id) AS ( \
                 SELECT gid FROM direct \
                 UNION SELECT i.\"hid\" FROM \"res_groups_implied_rel\" i JOIN granted g ON i.\"gid\" = g.id) \
             SELECT ARRAY(SELECT id FROM granted ORDER BY id), \
                    ARRAY(SELECT DISTINCT \"delegator_id\" FROM delegations ORDER BY 1), \
                    ARRAY(SELECT DISTINCT \"delegator_id\" FROM delegations WHERE \"include_approvals\" ORDER BY 1), \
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
            partner_id: row.try_get(5)?,
            company_id: user.company_id,
            company_ids: user.company_ids.clone(),
            group_ids: row.try_get(0)?,
            user_ids: with_user(row.try_get(1)?),
            approver_user_ids: with_user(row.try_get(2)?),
            team_user_ids: with_user(row.try_get(3)?),
            language: user.lang.clone(),
            today,
            generation: row.try_get(4)?,
        })
    }
}
