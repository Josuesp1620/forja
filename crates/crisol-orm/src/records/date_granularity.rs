use crisol_core::CrisolError;

/// How date and datetime fields are bucketed when grouping (`date_order:month`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateGranularity {
    Day,
    Month,
    Year,
}

impl DateGranularity {
    pub fn parse(text: &str) -> Result<Self, CrisolError> {
        match text {
            "day" => Ok(DateGranularity::Day),
            "month" => Ok(DateGranularity::Month),
            "year" => Ok(DateGranularity::Year),
            other => Err(CrisolError::InvalidDomain(format!(
                "unknown date grouping `{other}`"
            ))),
        }
    }

    /// `to_char` pattern of the bucket label, e.g. `2026-12` for months.
    pub fn pattern(self) -> &'static str {
        match self {
            DateGranularity::Day => "YYYY-MM-DD",
            DateGranularity::Month => "YYYY-MM",
            DateGranularity::Year => "YYYY",
        }
    }
}
