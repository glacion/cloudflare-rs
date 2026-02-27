use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_tlds`]
    ///
    ///[`Client::radar_get_tlds`]: crate::Client::radar_get_tlds
    #[derive(Debug, Clone)]
    pub struct RadarGetTlds<'a> {
        client: &'a crate::Client,
        format: Result<types::RadarGetTldsFormat, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        offset: Result<u64, String>,
        tld: Result<::std::string::String, String>,
        tld_manager: Result<types::RadarGetTldsTldManager, String>,
        tld_type: Result<types::RadarGetTldsTldType, String>,
    }
    impl<'a> RadarGetTlds<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                format: Err("format was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                offset: Err("offset was not initialized".to_string()),
                tld: Err("tld was not initialized".to_string()),
                tld_manager: Err("tld_manager was not initialized".to_string()),
                tld_type: Err("tld_type was not initialized".to_string()),
            }
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetTldsFormat>,
        {
            self.format = value
                .try_into()
                .map_err(|_| "conversion to `RadarGetTldsFormat` for format failed".to_string());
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

        pub fn offset<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<u64>,
        {
            self.offset = value
                .try_into()
                .map_err(|_| "conversion to `u64` for offset failed".to_string());
            self
        }

        pub fn tld<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.tld = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for tld failed".to_string()
            });
            self
        }

        pub fn tld_manager<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetTldsTldManager>,
        {
            self.tld_manager = value.try_into().map_err(|_| {
                "conversion to `RadarGetTldsTldManager` for tld_manager failed".to_string()
            });
            self
        }

        pub fn tld_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetTldsTldType>,
        {
            self.tld_type = value
                .try_into()
                .map_err(|_| "conversion to `RadarGetTldsTldType` for tld_type failed".to_string());
            self
        }

        ///Sends a `GET` request to `/radar/tlds`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                format,
                limit,
                offset,
                tld,
                tld_manager,
                tld_type,
            } = self;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let offset = offset.map_err(Error::InvalidRequest)?;
            let tld = tld.map_err(Error::InvalidRequest)?;
            let tld_manager = tld_manager.map_err(Error::InvalidRequest)?;
            let tld_type = tld_type.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/tlds", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("offset", &offset))
                .query(&progenitor_client::QueryParam::new("tld", &tld))
                .query(&progenitor_client::QueryParam::new(
                    "tldManager",
                    &tld_manager,
                ))
                .query(&progenitor_client::QueryParam::new("tldType", &tld_type))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_tlds",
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
