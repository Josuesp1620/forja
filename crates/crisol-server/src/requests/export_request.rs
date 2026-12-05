use serde::Deserialize;

/// `POST /models/{model}/export`.
#[derive(Debug, Deserialize)]
pub struct ExportRequest {
    pub ids: Vec<i64>,
    pub fields: Vec<String>,
}
