use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "open-mos-cli")]
#[command(about = "Open MOS — audit viewer and simulation runner")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the simulation
    Sim {
        /// Random seed for the simulation
        #[arg(short, long, default_value = "42")]
        seed: u64,
    },
    /// Audit log operations
    Audit {
        #[command(subcommand)]
        action: AuditAction,
    },
}

#[derive(Subcommand)]
enum AuditAction {
    /// Verify an audit log file
    Verify {
        /// Path to the audit log file
        file: String,
    },
    /// Display an audit log file
    Show {
        /// Path to the audit log file
        file: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Sim { seed } => {
            println!("Running simulation with seed: {seed}");
            println!("(Simulation engine not yet implemented — see US-001)");
        }
        Commands::Audit { action } => match action {
            AuditAction::Verify { file } => {
                println!("Verifying audit log: {file}");
                println!("(Audit verification not yet implemented — see US-006)");
            }
            AuditAction::Show { file } => {
                println!("Showing audit log: {file}");
                println!("(Audit viewer not yet implemented — see US-006)");
            }
        },
    }
}
