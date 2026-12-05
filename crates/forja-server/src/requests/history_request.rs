use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct HistoryRequest {
    pub id: i64,
}
