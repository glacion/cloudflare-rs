use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub struct WorkersArgs {
    #[command(subcommand)]
    pub command: WorkersCommand,
}

#[derive(Debug, Subcommand)]
pub enum WorkersCommand {
    Routes(WorkersRoutesArgs),
}

#[derive(Debug, Args)]
pub struct WorkersRoutesArgs {
    #[command(subcommand)]
    pub command: WorkersRoutesCommand,
}

#[derive(Debug, Subcommand)]
pub enum WorkersRoutesCommand {
    List {
        #[arg(long = "zone-id")]
        zone_id: String,
    },
    Create {
        #[arg(long = "zone-id")]
        zone_id: String,
        #[arg(long)]
        pattern: String,
        #[arg(long)]
        script: Option<String>,
    },
    Delete {
        #[arg(long = "zone-id")]
        zone_id: String,
        #[arg(long = "route-id")]
        route_id: String,
    },
}
