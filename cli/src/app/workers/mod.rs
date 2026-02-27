pub mod command;
pub mod runner;

pub use command::WorkersArgs;

use anyhow::Result;

use crate::app::AppContext;

pub fn run(ctx: &AppContext, args: WorkersArgs) -> Result<()> {
    runner::run(ctx, args)
}
