use super::DomainOperator;

/// One leaf of a domain: `('partner_id.name', 'ilike', 'acme')`.
#[derive(Debug, Clone, PartialEq)]
pub struct DomainCondition {
    /// Field path split on dots: `["partner_id", "name"]`.
    pub path: Vec<String>,
    pub operator: DomainOperator,
    pub value: serde_json::Value,
}

impl DomainCondition {
    pub fn new(path: &str, operator: DomainOperator, value: serde_json::Value) -> Self {
        Self {
            path: path.split('.').map(str::to_owned).collect(),
            operator,
            value,
        }
    }
}
