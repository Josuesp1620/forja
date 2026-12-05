use crate::ForjaError;

/// Operators accepted in a domain condition (Odoo compatible subset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainOperator {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    In,
    NotIn,
    Like,
    NotLike,
    InsensitiveLike,
    NotInsensitiveLike,
    RawLike,
    RawInsensitiveLike,
    /// `('order_line', 'any', [domain])` on relational fields.
    Any,
    NotAny,
}

impl DomainOperator {
    pub fn parse(symbol: &str) -> Result<Self, ForjaError> {
        Ok(match symbol {
            "=" | "==" => DomainOperator::Equal,
            "!=" | "<>" => DomainOperator::NotEqual,
            "<" => DomainOperator::Less,
            "<=" => DomainOperator::LessOrEqual,
            ">" => DomainOperator::Greater,
            ">=" => DomainOperator::GreaterOrEqual,
            "in" => DomainOperator::In,
            "not in" => DomainOperator::NotIn,
            "like" => DomainOperator::Like,
            "not like" => DomainOperator::NotLike,
            "ilike" => DomainOperator::InsensitiveLike,
            "not ilike" => DomainOperator::NotInsensitiveLike,
            "=like" => DomainOperator::RawLike,
            "=ilike" => DomainOperator::RawInsensitiveLike,
            "any" => DomainOperator::Any,
            "not any" => DomainOperator::NotAny,
            other => {
                return Err(ForjaError::InvalidDomain(format!(
                    "unsupported operator `{other}`"
                )));
            }
        })
    }

    pub fn is_negative(self) -> bool {
        matches!(
            self,
            DomainOperator::NotEqual
                | DomainOperator::NotIn
                | DomainOperator::NotLike
                | DomainOperator::NotInsensitiveLike
                | DomainOperator::NotAny
        )
    }
}
