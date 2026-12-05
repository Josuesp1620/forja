use std::collections::HashMap;

use crisol_orm::{Environment, OrmError};

/// Display names of records for many2one values: the model's `rec_name`
/// (`name` by default), or `Model #id` when there is none. Archived records
/// keep their name. One query per model.
pub struct DisplayNames;

impl DisplayNames {
    pub async fn resolve(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<HashMap<i64, String>, OrmError> {
        environment.display_names(model, ids).await
    }
}
