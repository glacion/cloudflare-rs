pub mod dns;
pub mod workers;
pub mod zones;

use anyhow::{Context, Result, bail};
use cloudflare::framework::client::blocking_api::HttpApiClient;
use cloudflare::framework::response::{ApiFailure, ApiResponse};
use std::fmt::Debug;

pub struct AppContext {
    pub client: HttpApiClient,
}

pub fn handle_response<T>(response: ApiResponse<T>) -> Result<()>
where
    T: Debug,
{
    match response {
        Ok(success) => {
            println!("{success:#?}");
            Ok(())
        }
        Err(ApiFailure::Error(status, errors)) => {
            bail!("Cloudflare API error (HTTP {status}): {errors:#?}")
        }
        Err(ApiFailure::Invalid(error)) => Err(error).context("failed to process API response"),
    }
}
