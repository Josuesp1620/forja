use super::SqlParameters;

/// A boolean SQL condition compiled once with its own bound parameters and
/// written against `ALIAS`, so it can be cached and embedded in any query
/// with `SqlParameters::append`. Record rules are kept this way.
#[derive(Debug, Clone)]
pub struct SqlFragment {
    pub sql: String,
    pub parameters: SqlParameters,
}

impl SqlFragment {
    /// The table alias a fragment is written against; replaced on embedding.
    pub const ALIAS: &'static str = "crisol_rule_target";

    pub fn new(sql: String, parameters: SqlParameters) -> Self {
        Self { sql, parameters }
    }

    /// A condition without parameters (`TRUE`, `FALSE`).
    pub fn constant(value: bool) -> Self {
        Self::new(
            if value { "TRUE" } else { "FALSE" }.to_owned(),
            SqlParameters::new(),
        )
    }

    /// Whether the condition is the literal `TRUE` (every record).
    pub fn is_true(&self) -> bool {
        self.sql == "TRUE"
    }

    pub fn is_false(&self) -> bool {
        self.sql == "FALSE"
    }
}
