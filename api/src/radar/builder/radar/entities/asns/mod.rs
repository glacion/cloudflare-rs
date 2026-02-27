use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_entities_asn_list`]
    ///
    ///[`Client::radar_get_entities_asn_list`]: crate::Client::radar_get_entities_asn_list
    #[derive(Debug, Clone)]
    pub struct RadarGetEntitiesAsnList<'a> {
        client: &'a crate::Client,
        asn: Result<::std::string::String, String>,
        format: Result<types::RadarGetEntitiesAsnListFormat, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        location: Result<types::RadarGetEntitiesAsnListLocation, String>,
        offset: Result<u64, String>,
        order_by: Result<types::RadarGetEntitiesAsnListOrderBy, String>,
    }
    impl<'a> RadarGetEntitiesAsnList<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                asn: Err("asn was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                offset: Err("offset was not initialized".to_string()),
                order_by: Err("order_by was not initialized".to_string()),
            }
        }

        pub fn asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.asn = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for asn failed".to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesAsnListFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesAsnListFormat` for format failed".to_string()
            });
            self
        }

        pub fn limit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::num::NonZeroU64>,
        {
            self.limit = value.try_into().map_err(|_| {
                "conversion to `:: std :: num :: NonZeroU64` for limit failed".to_string()
            });
            self
        }

        pub fn location<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesAsnListLocation>,
        {
            self.location = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesAsnListLocation` for location failed".to_string()
            });
            self
        }

        pub fn offset<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<u64>,
        {
            self.offset = value
                .try_into()
                .map_err(|_| "conversion to `u64` for offset failed".to_string());
            self
        }

        pub fn order_by<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesAsnListOrderBy>,
        {
            self.order_by = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesAsnListOrderBy` for order_by failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/entities/asns`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                asn,
                format,
                limit,
                location,
                offset,
                order_by,
            } = self;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let offset = offset.map_err(Error::InvalidRequest)?;
            let order_by = order_by.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/entities/asns", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("asn", &asn))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("offset", &offset))
                .query(&progenitor_client::QueryParam::new("orderBy", &order_by))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_entities_asn_list",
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

mod botnet_threat_feed;
mod by;
mod ip;

pub use botnet_threat_feed::*;
pub use by::*;
pub use ip::*;
