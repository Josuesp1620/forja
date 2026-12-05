use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct NameSearchRequest {
    #[serde(default)]
    pub query: String,
    pub limit: Option<i64>,
}

impl NameSearchRequest {
    pub const DEFAULT_LIMIT: i64 = 8;
}
