use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_geolocations`]
    ///
    ///[`Client::radar_get_geolocations`]: crate::Client::radar_get_geolocations
    #[derive(Debug, Clone)]
    pub struct RadarGetGeolocations<'a> {
        client: &'a crate::Client,
        format: Result<types::RadarGetGeolocationsFormat, String>,
        geo_id: Result<::std::string::String, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        location: Result<::std::string::String, String>,
        offset: Result<u64, String>,
    }
    impl<'a> RadarGetGeolocations<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                format: Err("format was not initialized".to_string()),
                geo_id: Err("geo_id was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                offset: Err("offset was not initialized".to_string()),
            }
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetGeolocationsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetGeolocationsFormat` for format failed".to_string()
            });
            self
        }

        pub fn geo_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.geo_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for geo_id failed".to_string()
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
            V: std::convert::TryInto<::std::string::String>,
        {
            self.location = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for location failed".to_string()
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

        ///Sends a `GET` request to `/radar/geolocations`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                format,
                geo_id,
                limit,
                location,
                offset,
            } = self;
            let format = format.map_err(Error::InvalidRequest)?;
            let geo_id = geo_id.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let offset = offset.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/geolocations", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("geoId", &geo_id))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("offset", &offset))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_geolocations",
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

mod by;

pub use by::*;
