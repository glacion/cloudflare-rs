use clap::{Args, Parser, Subcommand};

use crate::app::{dns::DnsArgs, workers::WorkersArgs, zones::ZonesArgs};

#[derive(Debug, Parser)]
#[command(name = env!("CARGO_PKG_NAME"), version = env!("CARGO_PKG_VERSION"))]
pub struct Cli {
    #[command(flatten)]
    pub auth: AuthConfig,

    #[arg(long = "api-base-url", env = "CLOUDFLARE_API_BASE_URL")]
    pub api_base_url: Option<String>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Args)]
pub struct AuthConfig {
    #[arg(long = "api-token", env = "CLOUDFLARE_API_TOKEN")]
    pub api_token: Option<String>,

    #[arg(long = "email", env = "CLOUDFLARE_EMAIL")]
    pub email: Option<String>,

    #[arg(long = "api-key", env = "CLOUDFLARE_API_KEY")]
    pub api_key: Option<String>,

    #[arg(long = "service-key", env = "CLOUDFLARE_SERVICE_KEY")]
    pub service_key: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Zones(ZonesArgs),
    Dns(DnsArgs),
    Workers(WorkersArgs),
}
