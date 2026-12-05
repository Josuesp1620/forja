use std::sync::Arc;

use forja_orm::{Environment, RegistryBuilder};
use forja_security::Authenticator;
use sqlx::postgres::PgPoolOptions;

use crate::module_catalog::ModuleCatalog;

/// `forja user-password admin`: sets a password (read from FORJA_PASSWORD).
pub struct UserPasswordCommand;

impl UserPasswordCommand {
    pub const PASSWORD_VARIABLE: &'static str = "FORJA_PASSWORD";

    pub async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        login: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let password = std::env::var(Self::PASSWORD_VARIABLE).map_err(|_| {
            format!(
                "set the password in the {} environment variable",
                Self::PASSWORD_VARIABLE
            )
        })?;
        let registry = Arc::new(RegistryBuilder::build(
            &catalog.modules(),
            &["base".to_owned()],
        )?);
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(database_url)
            .await?;
        let mut environment = Environment::begin(registry, &pool).await?;
        Authenticator::set_password(&mut environment, login, &password).await?;
        environment.commit().await?;
        println!("password of `{login}` updated");
        Ok(())
    }
}
