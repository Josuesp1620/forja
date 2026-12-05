mod bench;
mod cli_arguments;
mod commands;
mod filestore_location;
mod installed_modules;
mod module_catalog;

use clap::Parser;

use cli_arguments::{CliArguments, CliCommand};
use filestore_location::FilestoreLocation;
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
        CliCommand::Serve {
            listen,
            web_dir,
            secure_cookie,
            max_upload_size,
        } => {
            let filestore =
                FilestoreLocation::resolve(arguments.filestore.as_deref(), database_url)?;
            commands::ServeCommand::run(
                database_url,
                &catalog,
                listen,
                web_dir.as_deref(),
                secure_cookie,
                &filestore,
                max_upload_size,
            )
            .await?
        }
        CliCommand::I18nExport { module, lang } => {
            commands::TranslationExportCommand::run(&catalog, &module, lang.as_deref())?
        }
        CliCommand::PermissionImport { module, files } => {
            commands::PermissionImportCommand::run(database_url, &catalog, &module, &files).await?
        }
        CliCommand::LanguageInstall { codes, overwrite } => {
            commands::LanguageInstallCommand::run(database_url, &catalog, &codes, overwrite).await?
        }
        CliCommand::UserPassword { login } => {
            commands::UserPasswordCommand::run(database_url, &catalog, &login).await?
        }
        CliCommand::View { xml_id, modules } => {
            commands::ViewCommand::run(database_url, &catalog, &modules, &xml_id).await?
        }
        CliCommand::Inspect { target, modules } => {
            commands::InspectCommand::run(&catalog, &target, &modules)?
        }
        CliCommand::AttachmentGc { grace_minutes } => {
            let filestore =
                FilestoreLocation::resolve(arguments.filestore.as_deref(), database_url)?;
            commands::AttachmentGcCommand::run(database_url, &catalog, &filestore, grace_minutes)
                .await?
        }
        CliCommand::Bench { records } => {
            commands::BenchCommand::run(database_url, &catalog, records).await?
        }
    }
    Ok(())
}
