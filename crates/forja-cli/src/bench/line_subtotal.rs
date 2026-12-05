use forja_core::{FieldComputer, FieldValues, ForjaError, Value};

/// `price_subtotal = quantity * price_unit` for the benchmark lines.
pub struct LineSubtotal;

impl FieldComputer for LineSubtotal {
    fn compute(&self, record: &FieldValues) -> Result<Value, ForjaError> {
        let quantity = record
            .get("quantity")
            .and_then(Value::as_decimal)
            .unwrap_or_default();
        let price = record
            .get("price_unit")
            .and_then(Value::as_decimal)
            .unwrap_or_default();
        Ok(Value::Decimal(quantity * price))
    }
}
