use crate::{CrisolError, FieldValues};

/// A Rust struct that mirrors some fields of a model, so records can be
/// read as typed values instead of `FieldValues`.
pub trait TypedModel: Sized {
    /// The model whose records this struct reads.
    const MODEL: &'static str;
    /// The fields to read, one per struct field.
    const FIELD_NAMES: &'static [&'static str];

    fn from_values(values: &FieldValues) -> Result<Self, CrisolError>;
}
