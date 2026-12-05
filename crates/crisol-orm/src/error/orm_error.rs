use crisol_core::CrisolError;
use thiserror::Error;

/// Errors of the ORM: definition problems, validation and database failures.
#[derive(Debug, Error)]
pub enum OrmError {
    #[error(transparent)]
    Core(#[from] CrisolError),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("cannot bind value: {0}")]
    Binding(String),
    #[error("records not found in `{model}`: {ids:?}")]
    MissingRecords { model: String, ids: Vec<i64> },
    #[error("access denied to `{model}` records {ids:?} for the current companies")]
    AccessDenied { model: String, ids: Vec<i64> },
    #[error("attachment store error: {0}")]
    Attachment(String),
    #[error("`{model}.{method}` has no parent implementation to call")]
    NoParentMethod { model: String, method: String },
}
