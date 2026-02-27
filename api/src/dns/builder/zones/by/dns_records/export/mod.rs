use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::dns_records_for_a_zone_export_dns_records`]
    ///
    ///[`Client::dns_records_for_a_zone_export_dns_records`]: crate::Client::dns_records_for_a_zone_export_dns_records
    #[derive(Debug, Clone)]
    pub struct DnsRecordsForAZoneExportDnsRecords<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::DnsRecordsIdentifier, String>,
    }
    impl<'a> DnsRecordsForAZoneExportDnsRecords<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsIdentifier` for zone_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/dns_records/export`
        pub async fn send(self) -> Result<ResponseValue<ByteStream>, Error<()>> {
            let Self { client, zone_id } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/dns_records/export",
                client.baseurl,
                encode_path(&zone_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client.client.get(url).headers(header_map).build()?;
            let info = OperationInfo {
                operation_id: "dns_records_for_a_zone_export_dns_records",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => Ok(ResponseValue::stream(response)),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
