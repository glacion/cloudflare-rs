pub mod command;
pub mod runner;

pub use command::ZonesArgs;

use anyhow::Result;

use crate::app::AppContext;

pub fn run(ctx: &AppContext, args: ZonesArgs) -> Result<()> {
    runner::run(ctx, args)
}
