use forja_core::FieldValues;
use forja_orm::{Environment, MethodFuture, MethodHandler, NextMethod, RecordSet};

/// `res.partner.archive`: hides the contacts. Other modules may override it.
pub struct ArchivePartners;

impl ArchivePartners {
    pub const NAME: &'static str = "archive";
}

impl MethodHandler for ArchivePartners {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        records: RecordSet,
        _arguments: serde_json::Value,
        _next: NextMethod,
    ) -> MethodFuture<'a> {
        Box::pin(async move {
            records
                .write(environment, FieldValues::new().with("active", false))
                .await?;
            Ok(serde_json::Value::from(records.len()))
        })
    }
}
