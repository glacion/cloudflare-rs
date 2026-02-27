use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_zones_zone_id_logs_received`]
    ///
    ///[`Client::get_zones_zone_id_logs_received`]: crate::Client::get_zones_zone_id_logs_received
    #[derive(Debug, Clone)]
    pub struct GetZonesZoneIdLogsReceived<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::LogshareIdentifier, String>,
        count: Result<types::LogshareCount, String>,
        end: Result<types::LogshareEnd, String>,
        fields: Result<types::LogshareFields, String>,
        sample: Result<types::LogshareSample, String>,
        start: Result<types::LogshareStart, String>,
        timestamps: Result<types::LogshareTimestamps, String>,
    }
    impl<'a> GetZonesZoneIdLogsReceived<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                count: Err("count was not initialized".to_string()),
                end: Err("end was not initialized".to_string()),
                fields: Err("fields was not initialized".to_string()),
                sample: Err("sample was not initialized".to_string()),
                start: Err("start was not initialized".to_string()),
                timestamps: Err("timestamps was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogshareIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `LogshareIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn count<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogshareCount>,
        {
            self.count = value
                .try_into()
                .map_err(|_| "conversion to `LogshareCount` for count failed".to_string());
            self
        }

        pub fn end<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogshareEnd>,
        {
            self.end = value
                .try_into()
                .map_err(|_| "conversion to `LogshareEnd` for end failed".to_string());
            self
        }

        pub fn fields<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogshareFields>,
        {
            self.fields = value
                .try_into()
                .map_err(|_| "conversion to `LogshareFields` for fields failed".to_string());
            self
        }

        pub fn sample<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogshareSample>,
        {
            self.sample = value
                .try_into()
                .map_err(|_| "conversion to `LogshareSample` for sample failed".to_string());
            self
        }

        pub fn start<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogshareStart>,
        {
            self.start = value
                .try_into()
                .map_err(|_| "conversion to `LogshareStart` for start failed".to_string());
            self
        }

        pub fn timestamps<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogshareTimestamps>,
        {
            self.timestamps = value.try_into().map_err(|_| {
                "conversion to `LogshareTimestamps` for timestamps failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/logs/received`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                count,
                end,
                fields,
                sample,
                start,
                timestamps,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let count = count.map_err(Error::InvalidRequest)?;
            let end = end.map_err(Error::InvalidRequest)?;
            let fields = fields.map_err(Error::InvalidRequest)?;
            let sample = sample.map_err(Error::InvalidRequest)?;
            let start = start.map_err(Error::InvalidRequest)?;
            let timestamps = timestamps.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/logs/received",
                client.baseurl,
                encode_path(&zone_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .query(&progenitor_client::QueryParam::new("count", &count))
                .query(&progenitor_client::QueryParam::new("end", &end))
                .query(&progenitor_client::QueryParam::new("fields", &fields))
                .query(&progenitor_client::QueryParam::new("sample", &sample))
                .query(&progenitor_client::QueryParam::new("start", &start))
                .query(&progenitor_client::QueryParam::new(
                    "timestamps",
                    &timestamps,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_zones_zone_id_logs_received",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }

mod fields;

pub use fields::*;
