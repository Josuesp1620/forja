use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ReadRequest {
    pub ids: Vec<i64>,
    #[serde(default)]
    pub fields: Vec<String>,
}
