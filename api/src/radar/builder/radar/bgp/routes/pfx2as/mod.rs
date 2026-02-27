use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_bgp_pfx2as`]
    ///
    ///[`Client::radar_get_bgp_pfx2as`]: crate::Client::radar_get_bgp_pfx2as
    #[derive(Debug, Clone)]
    pub struct RadarGetBgpPfx2as<'a> {
        client: &'a crate::Client,
        format: Result<types::RadarGetBgpPfx2asFormat, String>,
        longest_prefix_match: Result<bool, String>,
        origin: Result<i64, String>,
        prefix: Result<::std::string::String, String>,
        rpki_status: Result<types::RadarGetBgpPfx2asRpkiStatus, String>,
    }
    impl<'a> RadarGetBgpPfx2as<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                format: Err("format was not initialized".to_string()),
                longest_prefix_match: Err("longest_prefix_match was not initialized".to_string()),
                origin: Err("origin was not initialized".to_string()),
                prefix: Err("prefix was not initialized".to_string()),
                rpki_status: Err("rpki_status was not initialized".to_string()),
            }
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpPfx2asFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpPfx2asFormat` for format failed".to_string()
            });
            self
        }

        pub fn longest_prefix_match<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.longest_prefix_match = value
                .try_into()
                .map_err(|_| "conversion to `bool` for longest_prefix_match failed".to_string());
            self
        }

        pub fn origin<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.origin = value
                .try_into()
                .map_err(|_| "conversion to `i64` for origin failed".to_string());
            self
        }

        pub fn prefix<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.prefix = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for prefix failed".to_string()
            });
            self
        }

        pub fn rpki_status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpPfx2asRpkiStatus>,
        {
            self.rpki_status = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpPfx2asRpkiStatus` for rpki_status failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/bgp/routes/pfx2as`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                format,
                longest_prefix_match,
                origin,
                prefix,
                rpki_status,
            } = self;
            let format = format.map_err(Error::InvalidRequest)?;
            let longest_prefix_match = longest_prefix_match.map_err(Error::InvalidRequest)?;
            let origin = origin.map_err(Error::InvalidRequest)?;
            let prefix = prefix.map_err(Error::InvalidRequest)?;
            let rpki_status = rpki_status.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/bgp/routes/pfx2as", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new(
                    "longestPrefixMatch",
                    &longest_prefix_match,
                ))
                .query(&progenitor_client::QueryParam::new("origin", &origin))
                .query(&progenitor_client::QueryParam::new("prefix", &prefix))
                .query(&progenitor_client::QueryParam::new(
                    "rpkiStatus",
                    &rpki_status,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_bgp_pfx2as",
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
