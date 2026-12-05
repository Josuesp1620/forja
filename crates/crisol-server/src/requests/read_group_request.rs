use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ReadGroupRequest {
    #[serde(default = "ReadGroupRequest::empty_domain")]
    pub domain: serde_json::Value,
    pub groupby: String,
    #[serde(default)]
    pub aggregates: Vec<String>,
}

impl ReadGroupRequest {
    fn empty_domain() -> serde_json::Value {
        serde_json::Value::Array(Vec::new())
    }
}
