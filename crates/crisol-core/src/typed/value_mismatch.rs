use crate::{CrisolError, Value};

/// Builds the error raised when a value cannot become the requested Rust type.
pub struct ValueMismatch;

impl ValueMismatch {
    pub fn error(expected: &str, found: &Value) -> CrisolError {
        CrisolError::Validation(format!("expected {expected}, found {found:?}"))
    }
}
