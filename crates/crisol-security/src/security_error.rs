use crisol_core::CrisolError;
use crisol_orm::OrmError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SecurityError {
    #[error(transparent)]
    Orm(#[from] OrmError),
    #[error("wrong login or password")]
    InvalidCredentials,
    #[error("not authenticated")]
    NotAuthenticated,
    #[error("password hashing failed: {0}")]
    Hashing(String),
    #[error("{0}")]
    InvalidPermission(String),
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

impl From<SecurityError> for OrmError {
    fn from(error: SecurityError) -> Self {
        match error {
            SecurityError::Orm(orm) => orm,
            other => OrmError::Core(CrisolError::Validation(other.to_string())),
        }
    }
}
