use serde::Deserialize;

/// `POST /models/{model}/onchange`: the values of a form and the field the
/// user just changed.
#[derive(Debug, Deserialize)]
pub struct OnchangeRequest {
    pub values: serde_json::Map<String, serde_json::Value>,
    pub field: String,
}
