use forja_core::ForjaError;
use forja_orm::OrmError;
use forja_views::ViewError;
use thiserror::Error;

/// Errors while reading, installing or resolving modules and their data.
#[derive(Debug, Error)]
pub enum LoaderError {
    #[error(transparent)]
    Orm(#[from] OrmError),
    #[error(transparent)]
    View(#[from] ViewError),
    #[error("cannot read `{path}`: {reason}")]
    File { path: String, reason: String },
    #[error("invalid manifest `{path}`: {reason}")]
    Manifest { path: String, reason: String },
    #[error("unknown language `{0}`")]
    UnknownLanguage(String),
    #[error("unknown external identifier `{0}`")]
    UnknownExternalIdentifier(String),
    #[error("{path}:{line}: {reason}")]
    Translation {
        path: String,
        line: usize,
        reason: String,
    },
    #[error("{file}: record `{xml_id}`: {reason}")]
    Data {
        file: String,
        xml_id: String,
        reason: String,
    },
}

impl From<ForjaError> for LoaderError {
    fn from(error: ForjaError) -> Self {
        LoaderError::Orm(OrmError::Core(error))
    }
}

impl From<sqlx::Error> for LoaderError {
    fn from(error: sqlx::Error) -> Self {
        LoaderError::Orm(OrmError::Database(error))
    }
}
