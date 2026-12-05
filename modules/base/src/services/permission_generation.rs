use crisol_orm::sql::SqlStatement;
use crisol_orm::{ChangeFuture, ChangeObserver, Environment};

/// Grows the generation of `crisol.permission.state` with every change of
/// roles, users, permissions, delegations or teams, in the same
/// transaction, so every process drops the rules it compiled before.
pub struct PermissionGeneration;

impl PermissionGeneration {
    pub const WATCHED_MODELS: [&'static str; 7] = [
        "res.groups",
        "res.users",
        "crisol.grant",
        "crisol.condition",
        "crisol.field.access",
        "crisol.delegation",
        "crisol.team",
    ];
}

impl ChangeObserver for PermissionGeneration {
    fn models(&self) -> &[&'static str] {
        &Self::WATCHED_MODELS
    }

    fn changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
    ) -> ChangeFuture<'a> {
        Box::pin(async move {
            environment
                .execute(SqlStatement::without_parameters(
                    "UPDATE \"crisol_permission_state\" SET \"generation\" = \"generation\" + 1"
                        .to_owned(),
                ))
                .await?;
            Ok(())
        })
    }
}
