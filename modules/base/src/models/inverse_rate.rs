use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};
use rust_decimal::Decimal;

/// Computes `inverse_company_rate = 1 / rate`, rounded like Odoo's rate
/// fields (12 decimals). A rate of zero has no inverse.
pub struct InverseRate;

impl InverseRate {
    pub const DECIMALS: u32 = 12;
}

impl FieldComputer for InverseRate {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let rate = record.get("rate").and_then(Value::as_decimal);
        Ok(match rate {
            Some(rate) if !rate.is_zero() => {
                Value::Decimal((Decimal::ONE / rate).round_dp(Self::DECIMALS).normalize())
            }
            _ => Value::Null,
        })
    }
}
