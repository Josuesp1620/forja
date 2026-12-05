use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;

use super::FieldValues;

/// A dynamically typed field value, as stored in a record.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    Decimal(Decimal),
    Text(String),
    Date(NaiveDate),
    DateTime(DateTime<Utc>),
    Json(serde_json::Value),
    /// Raw content written to a binary or image field.
    Bytes(Vec<u8>),
    /// Ids of a one2many or many2many field.
    Ids(Vec<i64>),
    /// New child records for a one2many field, created with their parent.
    Children(Vec<FieldValues>),
}

impl Value {
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    pub fn as_integer(&self) -> Option<i64> {
        match self {
            Value::Integer(number) => Some(*number),
            _ => None,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_decimal(&self) -> Option<Decimal> {
        match self {
            Value::Decimal(number) => Some(*number),
            Value::Integer(number) => Some(Decimal::from(*number)),
            _ => None,
        }
    }

    /// JSON representation used by the API (Odoo style: null becomes `false`,
    /// bytes become base64).
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Value::Null => serde_json::Value::Bool(false),
            Value::Boolean(flag) => serde_json::Value::Bool(*flag),
            Value::Integer(number) => serde_json::Value::from(*number),
            Value::Float(number) => serde_json::Value::from(*number),
            Value::Decimal(number) => serde_json::Value::String(number.normalize().to_string()),
            Value::Text(text) => serde_json::Value::String(text.clone()),
            Value::Date(date) => serde_json::Value::String(date.to_string()),
            Value::DateTime(moment) => serde_json::Value::String(moment.to_rfc3339()),
            Value::Json(json) => json.clone(),
            Value::Bytes(content) => serde_json::Value::String(STANDARD.encode(content)),
            Value::Ids(ids) => serde_json::Value::from(ids.clone()),
            Value::Children(children) => {
                serde_json::Value::Array(children.iter().map(FieldValues::to_json).collect())
            }
        }
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Value::Text(text.to_owned())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Value::Text(text)
    }
}

impl From<i64> for Value {
    fn from(number: i64) -> Self {
        Value::Integer(number)
    }
}

impl From<bool> for Value {
    fn from(flag: bool) -> Self {
        Value::Boolean(flag)
    }
}

impl From<Vec<u8>> for Value {
    fn from(content: Vec<u8>) -> Self {
        Value::Bytes(content)
    }
}

impl From<Decimal> for Value {
    fn from(number: Decimal) -> Self {
        Value::Decimal(number)
    }
}
