use clap::{Args, Subcommand, ValueEnum};

#[derive(Debug, Args)]
pub struct ZonesArgs {
    #[command(subcommand)]
    pub command: ZonesCommand,
}

#[derive(Debug, Subcommand)]
pub enum ZonesCommand {
    List {
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        status: Option<ZoneStatusArg>,
        #[arg(long)]
        page: Option<u32>,
        #[arg(long = "per-page")]
        per_page: Option<u32>,
    },
    Get {
        #[arg(long = "zone-id")]
        zone_id: String,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ZoneStatusArg {
    Active,
    Pending,
    Initializing,
    Moved,
    Deleted,
    Deactivated,
}
