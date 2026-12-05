use crisol_core::CrisolError;
use crisol_orm::OrmError;
use thiserror::Error;

use crate::Permission;

#[derive(Debug, Error)]
pub enum SecurityError {
    #[error(transparent)]
    Orm(#[from] OrmError),
    #[error("wrong login or password")]
    InvalidCredentials,
    #[error("not authenticated")]
    NotAuthenticated,
    #[error("you may not {} `{model}` records", permission.verb())]
    AccessDenied {
        model: String,
        permission: Permission,
    },
    #[error("password hashing failed: {0}")]
    Hashing(String),
}

impl From<CrisolError> for SecurityError {
    fn from(error: CrisolError) -> Self {
        SecurityError::Orm(OrmError::Core(error))
    }
}

impl From<sqlx::Error> for SecurityError {
    fn from(error: sqlx::Error) -> Self {
        SecurityError::Orm(OrmError::Database(error))
    }
}
