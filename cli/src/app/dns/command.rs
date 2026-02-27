use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub struct DnsArgs {
    #[command(subcommand)]
    pub command: DnsCommand,
}

#[derive(Debug, Subcommand)]
pub enum DnsCommand {
    List {
        #[arg(long = "zone-id")]
        zone_id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        page: Option<u32>,
        #[arg(long = "per-page")]
        per_page: Option<u32>,
    },
    CreateTxt {
        #[arg(long = "zone-id")]
        zone_id: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        content: String,
        #[arg(long)]
        ttl: Option<u32>,
        #[arg(long)]
        proxied: Option<bool>,
    },
    Delete {
        #[arg(long = "zone-id")]
        zone_id: String,
        #[arg(long = "record-id")]
        record_id: String,
    },
}
