use super::DomainCondition;

/// A search filter as a tree. Parsed from Odoo's prefix notation by `DomainParser`.
#[derive(Debug, Clone, PartialEq)]
pub enum Domain {
    True,
    False,
    And(Vec<Domain>),
    Or(Vec<Domain>),
    Not(Box<Domain>),
    Condition(DomainCondition),
}

impl Domain {
    pub fn all() -> Self {
        Domain::True
    }

    pub fn condition(
        path: &str,
        operator: super::DomainOperator,
        value: serde_json::Value,
    ) -> Self {
        Domain::Condition(DomainCondition::new(path, operator, value))
    }

    pub fn and(self, other: Domain) -> Self {
        match (self, other) {
            (Domain::True, domain) | (domain, Domain::True) => domain,
            (Domain::And(mut left), Domain::And(right)) => {
                left.extend(right);
                Domain::And(left)
            }
            (Domain::And(mut left), domain) => {
                left.push(domain);
                Domain::And(left)
            }
            (left, right) => Domain::And(vec![left, right]),
        }
    }

    /// Whether any condition starts with this field.
    pub fn mentions(&self, field_name: &str) -> bool {
        match self {
            Domain::True | Domain::False => false,
            Domain::And(terms) | Domain::Or(terms) => {
                terms.iter().any(|term| term.mentions(field_name))
            }
            Domain::Not(term) => term.mentions(field_name),
            Domain::Condition(condition) => condition
                .path
                .first()
                .is_some_and(|first| first == field_name),
        }
    }
}
