use crisol_orm::SchemaReport;

/// What an installation did.
#[derive(Debug, Default)]
pub struct InstallReport {
    pub schema: SchemaReport,
    pub modules: Vec<String>,
    pub records_created: usize,
    pub records_updated: usize,
}
