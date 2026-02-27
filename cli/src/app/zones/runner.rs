use anyhow::Result;
use cloudflare::endpoints::zones::zone;

use crate::app::{AppContext, handle_response};

use super::command::{ZoneStatusArg, ZonesArgs, ZonesCommand};

pub fn run(ctx: &AppContext, args: ZonesArgs) -> Result<()> {
    match args.command {
        ZonesCommand::List {
            name,
            status,
            page,
            per_page,
        } => {
            let endpoint = zone::ListZones {
                params: zone::ListZonesParams {
                    name,
                    status: status.map(map_zone_status),
                    page,
                    per_page,
                    order: None,
                    direction: None,
                    search_match: None,
                },
            };
            handle_response(ctx.client.request(&endpoint))
        }
        ZonesCommand::Get { zone_id } => {
            let endpoint = zone::ZoneDetails {
                identifier: &zone_id,
            };
            handle_response(ctx.client.request(&endpoint))
        }
    }
}

fn map_zone_status(status: ZoneStatusArg) -> zone::Status {
    match status {
        ZoneStatusArg::Active => zone::Status::Active,
        ZoneStatusArg::Pending => zone::Status::Pending,
        ZoneStatusArg::Initializing => zone::Status::Initializing,
        ZoneStatusArg::Moved => zone::Status::Moved,
        ZoneStatusArg::Deleted => zone::Status::Deleted,
        ZoneStatusArg::Deactivated => zone::Status::Deactivated,
    }
}
