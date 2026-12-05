use serde::Deserialize;

/// `POST /permissions/explain`.
#[derive(Debug, Deserialize)]
pub struct ExplainRequest {
    pub user_id: i64,
    pub model: String,
    pub operation: String,
    #[serde(default)]
    pub record_id: Option<i64>,
}
