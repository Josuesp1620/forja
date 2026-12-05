/// What a user may do with one field of a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FieldAccessLevel {
    /// Left out of reads, views, exports and searches; never written.
    Hidden,
    /// Read, but writes are refused.
    ReadOnly,
    /// Read and written as the field itself allows.
    Editable,
}

impl FieldAccessLevel {
    pub fn code(self) -> &'static str {
        match self {
            FieldAccessLevel::Hidden => "hidden",
            FieldAccessLevel::ReadOnly => "readonly",
            FieldAccessLevel::Editable => "editable",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "hidden" => Some(FieldAccessLevel::Hidden),
            "readonly" => Some(FieldAccessLevel::ReadOnly),
            "editable" => Some(FieldAccessLevel::Editable),
            _ => None,
        }
    }
}
