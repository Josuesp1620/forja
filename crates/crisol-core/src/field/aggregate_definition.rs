use super::AggregateFunction;

/// A stored field computed over a one2many, e.g. `sum(order_line.price_subtotal)`.
/// It is refreshed with one set-based UPDATE whenever the children change.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateDefinition {
    pub function: AggregateFunction,
    /// The one2many field on the same model.
    pub relation_field: String,
    /// The field on the child model; `None` only for `count`.
    pub target_field: Option<String>,
}

impl AggregateDefinition {
    pub fn sum(relation_field: &str, target_field: &str) -> Self {
        Self::of(AggregateFunction::Sum, relation_field, Some(target_field))
    }

    pub fn count(relation_field: &str) -> Self {
        Self::of(AggregateFunction::Count, relation_field, None)
    }

    pub fn of(
        function: AggregateFunction,
        relation_field: &str,
        target_field: Option<&str>,
    ) -> Self {
        Self {
            function,
            relation_field: relation_field.to_owned(),
            target_field: target_field.map(str::to_owned),
        }
    }
}
