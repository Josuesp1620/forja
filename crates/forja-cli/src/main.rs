mod bench;
mod cli_arguments;
mod commands;
mod module_catalog;

use clap::Parser;

use cli_arguments::{CliArguments, CliCommand};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let arguments = CliArguments::parse();
    match arguments.command {
        CliCommand::DbSync { modules } => {
            commands::DatabaseSyncCommand::run(&arguments.database_url, &modules).await?
        }
        CliCommand::Inspect { target, modules } => {
            commands::InspectCommand::run(&target, &modules)?
        }
        CliCommand::Bench { records } => {
            commands::BenchCommand::run(&arguments.database_url, records).await?
        }
    }
    Ok(())
}
