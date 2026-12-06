use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crisol_core::{CrisolError, FieldKind, Value};
use rust_decimal::Decimal;
use serde_json::Value as Json;

use crate::ContentHash;

/// Converts API/domain JSON into typed values. Follows Odoo: `false` means
/// "no value" for every non-boolean field. Binary fields take base64 content,
/// or an existing content reference (64 hex digits) to reuse stored content.
pub struct JsonValueReader;

impl JsonValueReader {
    pub fn read(kind: &FieldKind, json: &Json) -> Result<Value, CrisolError> {
        let invalid =
            || CrisolError::Validation(format!("{json} is not a valid {} value", kind.type_name()));
        Ok(match (kind, json) {
            (FieldKind::Boolean, Json::Bool(flag)) => Value::Boolean(*flag),
            (FieldKind::Boolean, Json::Null) => Value::Boolean(false),
            (_, Json::Null) | (_, Json::Bool(false)) => Value::Null,
            (FieldKind::Char | FieldKind::Text | FieldKind::Html, Json::String(text)) => {
                Value::Text(text.clone())
            }
            (FieldKind::Selection(options), Json::String(text)) => {
                // A selection without options takes them from a method; the
                // ORM checks those when the value is written.
                if !options.is_empty() && !options.iter().any(|option| &option.value == text) {
                    return Err(CrisolError::Validation(format!(
                        "`{text}` is not an allowed option"
                    )));
                }
                Value::Text(text.clone())
            }
            (FieldKind::Integer | FieldKind::Many2one { .. }, Json::Number(number)) => {
                Value::Integer(number.as_i64().ok_or_else(invalid)?)
            }
            (FieldKind::Many2one { .. }, Json::Array(pair)) => {
                Value::Integer(pair.first().and_then(Json::as_i64).ok_or_else(invalid)?)
            }
            (FieldKind::Float, Json::Number(number)) => {
                Value::Float(number.as_f64().ok_or_else(invalid)?)
            }
            (FieldKind::Monetary, Json::Number(number)) => Value::Decimal(
                number
                    .to_string()
                    .parse::<Decimal>()
                    .map_err(|_| invalid())?,
            ),
            (FieldKind::Monetary, Json::String(text)) => {
                Value::Decimal(text.parse::<Decimal>().map_err(|_| invalid())?)
            }
            (FieldKind::Date | FieldKind::DateTime, Json::String(text)) => {
                Value::Text(text.clone())
            }
            (FieldKind::Json, other) => Value::Json(other.clone()),
            (FieldKind::Properties, Json::Object(_)) => Value::Json(json.clone()),
            (FieldKind::Binary | FieldKind::Image { .. }, Json::String(text)) => {
                if ContentHash::is_valid(text) {
                    Value::Text(text.clone())
                } else {
                    Value::Bytes(STANDARD.decode(text).map_err(|_| invalid())?)
                }
            }
            (FieldKind::One2many { .. } | FieldKind::Many2many { .. }, Json::Array(items)) => {
                Value::Ids(
                    items
                        .iter()
                        .map(|item| item.as_i64().ok_or_else(invalid))
                        .collect::<Result<_, _>>()?,
                )
            }
            _ => return Err(invalid()),
        })
    }

    /// Reads a JSON list (for `in` / `not in`), or a single value as a list of one.
    pub fn read_list(kind: &FieldKind, json: &Json) -> Result<Vec<Value>, CrisolError> {
        match json {
            Json::Array(items) => items.iter().map(|item| Self::read(kind, item)).collect(),
            single => Ok(vec![Self::read(kind, single)?]),
        }
    }
}
