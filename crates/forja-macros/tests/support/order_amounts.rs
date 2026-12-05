use forja_core::{FieldComputer, FieldValues, ForjaError, Value};
use rust_decimal::Decimal;

/// Line subtotal: quantity times unit price.
pub struct LineSubtotal;

impl FieldComputer for LineSubtotal {
    fn compute(&self, record: &FieldValues) -> Result<Value, ForjaError> {
        let quantity = record.get("quantity").and_then(Value::as_decimal);
        let price = record.get("price_unit").and_then(Value::as_decimal);
        Ok(Value::Decimal(
            quantity.unwrap_or_default() * price.unwrap_or_default(),
        ))
    }
}

/// Order total: untaxed amount plus 18% tax.
pub struct OrderTotal;

impl FieldComputer for OrderTotal {
    fn compute(&self, record: &FieldValues) -> Result<Value, ForjaError> {
        let untaxed = record
            .get("amount_untaxed")
            .and_then(Value::as_decimal)
            .unwrap_or_default();
        Ok(Value::Decimal((untaxed * Decimal::new(118, 2)).round_dp(2)))
    }
}
