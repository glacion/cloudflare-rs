use anyhow::Result;
use cloudflare::endpoints::dns::dns as dns_records;

use crate::app::{AppContext, handle_response};

use super::command::{DnsArgs, DnsCommand};

pub fn run(ctx: &AppContext, args: DnsArgs) -> Result<()> {
    match args.command {
        DnsCommand::List {
            zone_id,
            name,
            page,
            per_page,
        } => {
            let endpoint = dns_records::ListDnsRecords {
                zone_identifier: &zone_id,
                params: dns_records::ListDnsRecordsParams {
                    record_type: None,
                    name,
                    page,
                    per_page,
                    order: None,
                    direction: None,
                    search_match: None,
                },
            };
            handle_response(ctx.client.request(&endpoint))
        }
        DnsCommand::CreateTxt {
            zone_id,
            name,
            content,
            ttl,
            proxied,
        } => {
            let endpoint = dns_records::CreateDnsRecord {
                zone_identifier: &zone_id,
                params: dns_records::CreateDnsRecordParams {
                    ttl,
                    priority: None,
                    proxied,
                    name: &name,
                    content: dns_records::DnsContent::TXT { content },
                },
            };
            handle_response(ctx.client.request(&endpoint))
        }
        DnsCommand::Delete { zone_id, record_id } => {
            let endpoint = dns_records::DeleteDnsRecord {
                zone_identifier: &zone_id,
                identifier: &record_id,
            };
            handle_response(ctx.client.request(&endpoint))
        }
    }
}
