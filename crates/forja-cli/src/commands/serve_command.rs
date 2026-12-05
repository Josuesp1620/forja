use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use forja_loader::{TranslationCatalog, Translator};
use forja_orm::RegistryBuilder;
use forja_server::{ForjaServer, ServerState};
use sqlx::postgres::PgPoolOptions;

use crate::installed_modules::InstalledModules;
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
        let installed = InstalledModules::read(&pool).await?;
        let modules = catalog.modules();
        let registry = Arc::new(RegistryBuilder::build(&modules, &installed)?);
        let translator = Arc::new(Translator::from_modules(&modules, registry.module_order())?);
        let translations = Arc::new(TranslationCatalog::from_modules(&modules)?);
        println!("modules: {}", registry.module_order().join(", "));
        let state = ServerState {
            registry,
            pool,
            translator,
            translations,
            secure_cookie,
        };
        let router = ForjaServer::router(state, web_directory);
        ForjaServer::serve(router, listen).await?;
        Ok(())
    }
}
