use std::collections::HashSet;
use std::time::{Duration, SystemTime};

use sqlx::Row;

use super::{AttachmentStore, FieldAttachments};
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, OrmError};

/// Deletes the stored contents no `ir.attachment` row points to any more
/// (Odoo's `_gc_file_store`). Contents written during the last `grace`
/// period are kept: a transaction that has not committed yet may be about
/// to reference them.
pub struct AttachmentGarbageCollector;

impl AttachmentGarbageCollector {
    /// Odoo keeps files touched by running transactions; Crisol keeps the
    /// files of the last hour.
    pub const DEFAULT_GRACE: Duration = Duration::from_secs(60 * 60);

    /// Returns the number of contents deleted.
    pub async fn collect(
        environment: &mut Environment,
        store: &dyn AttachmentStore,
        grace: Duration,
    ) -> Result<usize, OrmError> {
        let referenced = Self::referenced(environment).await?;
        let threshold = SystemTime::now()
            .checked_sub(grace)
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let mut removed = 0;
        for (reference, modified) in store.references().await? {
            if modified < threshold && !referenced.contains(&reference) {
                store.remove(&reference).await?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    async fn referenced(environment: &mut Environment) -> Result<HashSet<String>, OrmError> {
        let sql = format!(
            "SELECT DISTINCT \"checksum\" FROM {} WHERE \"checksum\" IS NOT NULL",
            SqlIdentifier::quote(FieldAttachments::TABLE)?
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, SqlParameters::new()))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<String, _>(0).map_err(OrmError::from))
            .collect()
    }
}
