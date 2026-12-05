use std::sync::Arc;

use crisol_loader::TranslationCatalog;
use crisol_orm::Registry;
use sqlx::PgPool;

/// What every request shares: the registry, the pool and the translation files.
#[derive(Clone)]
pub struct ServerState {
    pub registry: Arc<Registry>,
    pub pool: PgPool,
    /// The modules' `.po` files: server messages, and the terms loaded
    /// when a language is activated through the API.
    pub translations: Arc<TranslationCatalog>,
    /// Mark the session cookie `Secure` (behind HTTPS).
    pub secure_cookie: bool,
}
