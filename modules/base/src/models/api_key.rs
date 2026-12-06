use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_core::{CodeTerm, CrisolError};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use crisol_security::ApiKeyAuthenticator;

use super::User;
use crate::services::IdentityCheck;

/// `res.users.apikeys`: keys a user's programs send as `Authorization: Bearer
/// <key>` instead of logging in. Only a hash of the key is stored; the key
/// itself is shown once, when it is generated.
#[model(
    name = "res.users.apikeys",
    description = "Users API Keys",
    order = "id desc",
    rec_name = "name"
)]
pub struct ApiKey {
    pub id: i64,
    #[field(
        string = "Description",
        help = "What the key is used for",
        required,
        readonly
    )]
    pub name: String,
    #[field(
        string = "User",
        help = "User the key logs in as",
        required,
        readonly,
        index,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(
        string = "Scope",
        help = "What the key may be used for; empty means the whole API",
        readonly
    )]
    pub scope: Option<String>,
    #[field(
        string = "Expiration Date",
        help = "The key stops working after this moment; empty means it never expires",
        readonly
    )]
    pub expiration_date: Option<DateTime<Utc>>,
    #[field(
        string = "Index",
        help = "First characters of the key, to find it",
        required,
        readonly,
        sensitive,
        index
    )]
    pub index: String,
    #[field(
        string = "Key",
        help = "SHA-256 of the key",
        required,
        readonly,
        sensitive
    )]
    pub key: String,
}

#[methods]
impl ApiKey {
    pub const DESCRIPTION_REQUIRED: CodeTerm =
        CodeTerm::new("base", "The API key needs a description.", file!());
    pub const INVALID_EXPIRATION: CodeTerm = CodeTerm::new(
        "base",
        "The expiration date must be a future date and time.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 2] = [Self::DESCRIPTION_REQUIRED, Self::INVALID_EXPIRATION];

    /// Delete API key: after the identity check, the key stops working
    #[api(write, permission = "res.users.apikeys.unlink")]
    async fn remove(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        if let Some(check) =
            IdentityCheck::require(environment, &records, "remove", &arguments).await?
        {
            return Ok(check);
        }
        records.unlink(environment).await?;
        Ok(serde_json::json!({ "type": "ir.actions.act_window_close" }))
    }

    /// Generate an API key for the current user; the key is returned once
    #[api(write, permission = "res.users.apikeys.generate")]
    async fn generate(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = records;
        let invalid =
            |term: CodeTerm| OrmError::Core(CrisolError::Validation(term.source.to_owned()));
        let name = arguments
            .get("name")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .ok_or_else(|| invalid(Self::DESCRIPTION_REQUIRED))?;
        let scope = arguments.get("scope").and_then(serde_json::Value::as_str);
        let expiration_date = match arguments
            .get("expiration_date")
            .and_then(serde_json::Value::as_str)
        {
            Some(text) => Some(
                DateTime::parse_from_rfc3339(text)
                    .map(|moment| moment.with_timezone(&Utc))
                    .ok()
                    .filter(|moment| *moment > Utc::now())
                    .ok_or_else(|| invalid(Self::INVALID_EXPIRATION))?,
            ),
            None => None,
        };
        let user_id = environment.user_id().unwrap_or_default();
        let key = ApiKeyAuthenticator::generate(environment, user_id, name, scope, expiration_date)
            .await
            .map_err(|error| OrmError::Core(CrisolError::Validation(error.to_string())))?;
        Ok(serde_json::json!({ "key": key }))
    }
}
