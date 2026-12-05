use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use forja_loader::Translator;
use forja_orm::RegistryBuilder;
use forja_server::{ForjaServer, ServerState};
use sqlx::Row;
use sqlx::postgres::PgPoolOptions;

use crate::module_catalog::ModuleCatalog;

/// `forja serve`: the API and the web client for the modules installed in the database.
pub struct ServeCommand;

impl ServeCommand {
    pub const POOL_SIZE: u32 = 16;

    pub async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        listen: SocketAddr,
        web_directory: Option<&Path>,
        secure_cookie: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pool = PgPoolOptions::new()
            .max_connections(Self::POOL_SIZE)
            .connect(database_url)
            .await?;
        let installed: Vec<String> = sqlx::query(
            "SELECT name FROM ir_module_module WHERE state = 'installed' ORDER BY name",
        )
        .fetch_all(&pool)
        .await
        .map_err(|error| {
            format!("no Forja database here, run `forja module-install` first ({error})")
        })?
        .iter()
        .map(|row| row.get(0))
        .collect();
        let modules = catalog.modules();
        let registry = Arc::new(RegistryBuilder::build(&modules, &installed)?);
        let translator = Arc::new(Translator::from_modules(&modules, registry.module_order())?);
        println!("modules: {}", registry.module_order().join(", "));
        let state = ServerState {
            registry,
            pool,
            translator,
            secure_cookie,
        };
        let router = ForjaServer::router(state, web_directory);
        ForjaServer::serve(router, listen).await?;
        Ok(())
    }
}
