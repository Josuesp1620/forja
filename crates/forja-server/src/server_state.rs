use std::sync::Arc;

use forja_loader::Translator;
use forja_orm::Registry;
use sqlx::PgPool;

/// What every request shares: the registry, the pool and the translations.
#[derive(Clone)]
pub struct ServerState {
    pub registry: Arc<Registry>,
    pub pool: PgPool,
    pub translator: Arc<Translator>,
    /// Mark the session cookie `Secure` (behind HTTPS).
    pub secure_cookie: bool,
}
