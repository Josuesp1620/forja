use super::SqlParameters;

/// SQL text plus its bound parameters, ready to execute.
#[derive(Debug)]
pub struct SqlStatement {
    pub sql: String,
    pub parameters: SqlParameters,
}

impl SqlStatement {
    pub fn new(sql: String, parameters: SqlParameters) -> Self {
        Self { sql, parameters }
    }

    pub fn without_parameters(sql: String) -> Self {
        Self::new(sql, SqlParameters::new())
    }
}
