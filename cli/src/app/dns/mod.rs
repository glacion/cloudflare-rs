pub mod command;
pub mod runner;

pub use command::DnsArgs;

use anyhow::Result;

use crate::app::AppContext;

pub fn run(ctx: &AppContext, args: DnsArgs) -> Result<()> {
    runner::run(ctx, args)
}
