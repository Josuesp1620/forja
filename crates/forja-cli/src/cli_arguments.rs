use clap::{Parser, Subcommand};

/// Command line of the `forja` binary.
#[derive(Parser)]
#[command(name = "forja", version, about = "Forja ERP")]
pub struct CliArguments {
    #[arg(
        long,
        env = "DATABASE_URL",
        global = true,
        default_value = "postgres://forja:forja@127.0.0.1:55432/forja"
    )]
    pub database_url: String,
    #[command(subcommand)]
    pub command: CliCommand,
}

#[derive(Subcommand)]
pub enum CliCommand {
    /// Create or update the tables of the given modules (never drops anything).
    DbSync {
        #[arg(long, value_delimiter = ',', default_value = "base")]
        modules: Vec<String>,
    },
    /// Show a model (`res.partner`) or a method chain (`res.partner.archive`).
    Inspect {
        target: String,
        #[arg(long, value_delimiter = ',', default_value = "base")]
        modules: Vec<String>,
    },
    /// Measure the ORM on a throw-away database.
    Bench {
        #[arg(long, default_value_t = 100_000)]
        records: usize,
    },
}
