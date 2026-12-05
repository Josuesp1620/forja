use std::fmt;

use super::{FromFieldValue, ValueMismatch};
use crate::{CrisolError, Value};

/// The value of an `image` field as read: the SHA-256 reference of its content
/// in the attachment store. In a `#[model]` struct, a field of this type
/// declares an `image` field; use `Option<Image>` when it may be empty.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Image(String);

impl Image {
    pub fn new(reference: &str) -> Self {
        Self(reference.to_owned())
    }

    /// The content reference, to load the bytes from the attachment store.
    pub fn reference(&self) -> &str {
        &self.0
    }
}

impl FromFieldValue for Image {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Text(reference) => Ok(Self(reference.clone())),
            other => Err(ValueMismatch::error("a content reference", other)),
        }
    }
}

impl fmt::Debug for Image {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Image({})", self.0)
    }
}
