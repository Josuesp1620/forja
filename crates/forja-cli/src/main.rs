mod bench;
mod cli_arguments;
mod commands;
mod module_catalog;

use clap::Parser;

use cli_arguments::{CliArguments, CliCommand};
use module_catalog::ModuleCatalog;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let arguments = CliArguments::parse();
    let catalog = ModuleCatalog::load(arguments.addons_path.as_deref())?;
    let database_url = arguments.database_url.as_str();
    match arguments.command {
        CliCommand::DbSync { modules } => {
            commands::DatabaseSyncCommand::run(database_url, &catalog, &modules).await?
        }
        CliCommand::ModuleInstall { modules } => {
            commands::ModuleInstallCommand::run(database_url, &catalog, &modules).await?
        }
        CliCommand::View { xml_id, modules } => {
            commands::ViewCommand::run(database_url, &catalog, &modules, &xml_id).await?
        }
        CliCommand::Inspect { target, modules } => {
            commands::InspectCommand::run(&catalog, &target, &modules)?
        }
        CliCommand::Bench { records } => {
            commands::BenchCommand::run(database_url, &catalog, records).await?
        }
    }
    Ok(())
}
