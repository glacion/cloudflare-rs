use anyhow::Result;
use cloudflare::endpoints::workers;

use crate::app::{AppContext, handle_response};

use super::command::{WorkersArgs, WorkersCommand, WorkersRoutesCommand};

pub fn run(ctx: &AppContext, args: WorkersArgs) -> Result<()> {
    match args.command {
        WorkersCommand::Routes(routes_args) => match routes_args.command {
            WorkersRoutesCommand::List { zone_id } => {
                let endpoint = workers::ListRoutes {
                    zone_identifier: &zone_id,
                };
                handle_response(ctx.client.request(&endpoint))
            }
            WorkersRoutesCommand::Create {
                zone_id,
                pattern,
                script,
            } => {
                let endpoint = workers::CreateRoute {
                    zone_identifier: &zone_id,
                    params: workers::CreateRouteParams { pattern, script },
                };
                handle_response(ctx.client.request(&endpoint))
            }
            WorkersRoutesCommand::Delete { zone_id, route_id } => {
                let endpoint = workers::DeleteRoute {
                    zone_identifier: &zone_id,
                    identifier: &route_id,
                };
                handle_response(ctx.client.request(&endpoint))
            }
        },
    }
}
