mod app;
mod cli;

use anyhow::{Context, Result, bail};
use app::AppContext;
use clap::Parser;
use cli::{AuthConfig, Cli, Command};
use cloudflare::framework::Environment;
use cloudflare::framework::auth::Credentials;
use cloudflare::framework::client::ClientConfig;
use cloudflare::framework::client::blocking_api::HttpApiClient;
use std::process;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error:#}");
        process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let credentials = build_credentials(&cli.auth)?;
    let environment = match cli.api_base_url {
        Some(base) => Environment::Custom(base),
        None => Environment::Production,
    };

    let client = HttpApiClient::new(credentials, ClientConfig::default(), environment)
        .context("failed to initialize Cloudflare API client")?;

    let ctx = AppContext { client };

    match cli.command {
        Command::Zones(args) => app::zones::run(&ctx, args)?,
        Command::Dns(args) => app::dns::run(&ctx, args)?,
        Command::Workers(args) => app::workers::run(&ctx, args)?,
    }

    Ok(())
}

fn build_credentials(auth: &AuthConfig) -> Result<Credentials> {
    if let Some(token) = &auth.api_token {
        return Ok(Credentials::UserAuthToken {
            token: token.to_owned(),
        });
    }

    if let Some(service_key) = &auth.service_key {
        return Ok(Credentials::Service {
            key: service_key.to_owned(),
        });
    }

    match (&auth.email, &auth.api_key) {
        (Some(email), Some(key)) => Ok(Credentials::UserAuthKey {
            email: email.to_owned(),
            key: key.to_owned(),
        }),
        (Some(_), None) => bail!("--api-key is required when --email is provided"),
        (None, Some(_)) => bail!("--email is required when --api-key is provided"),
        (None, None) => bail!(
            "missing credentials: provide one of --api-token, --service-key, or --email with --api-key"
        ),
    }
}
