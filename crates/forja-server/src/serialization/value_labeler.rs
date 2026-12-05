use std::collections::HashMap;

use forja_core::{FieldDefinition, FieldKind, Value};
use forja_loader::{CodeTerm, Translator};

/// Human text for a field value: option labels, record names, Yes/No, or
/// the translated "None" for empty values.
pub struct ValueLabeler<'a> {
    pub translator: &'a Translator,
    pub language: &'a str,
    /// Display names of the many2one values involved, by id.
    pub names: &'a HashMap<i64, String>,
}

impl ValueLabeler<'_> {
    pub const EMPTY: CodeTerm = CodeTerm::new("base", "None", file!());
    pub const YES: CodeTerm = CodeTerm::new("base", "Yes", file!());
    pub const NO: CodeTerm = CodeTerm::new("base", "No", file!());

    pub fn label(&self, field: &FieldDefinition, value: &Value) -> String {
        match (&field.kind, value) {
            (_, Value::Null) => self.translate(Self::EMPTY.source),
            (FieldKind::Boolean, Value::Boolean(flag)) => self.translate(if *flag {
                Self::YES.source
            } else {
                Self::NO.source
            }),
            (FieldKind::Selection(options), Value::Text(text)) => options
                .iter()
                .find(|option| &option.value == text)
                .map_or_else(|| text.clone(), |option| self.translate(&option.label)),
            (FieldKind::Many2one { .. }, Value::Integer(id)) => self
                .names
                .get(id)
                .cloned()
                .unwrap_or_else(|| format!("#{id}")),
            (_, Value::Text(text)) => text.clone(),
            (_, Value::Decimal(number)) => number.normalize().to_string(),
            (_, other) => match other.to_json() {
                serde_json::Value::String(text) => text,
                json => json.to_string(),
            },
        }
    }

    fn translate(&self, text: &str) -> String {
        self.translator.translate(self.language, text)
    }
}
