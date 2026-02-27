use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_bgp_routes_realtime`]
    ///
    ///[`Client::radar_get_bgp_routes_realtime`]: crate::Client::radar_get_bgp_routes_realtime
    #[derive(Debug, Clone)]
    pub struct RadarGetBgpRoutesRealtime<'a> {
        client: &'a crate::Client,
        format: Result<types::RadarGetBgpRoutesRealtimeFormat, String>,
        prefix: Result<::std::string::String, String>,
    }
    impl<'a> RadarGetBgpRoutesRealtime<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                format: Err("format was not initialized".to_string()),
                prefix: Err("prefix was not initialized".to_string()),
            }
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpRoutesRealtimeFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpRoutesRealtimeFormat` for format failed".to_string()
            });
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

        ///Sends a `GET` request to `/radar/bgp/routes/realtime`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                format,
                prefix,
            } = self;
            let format = format.map_err(Error::InvalidRequest)?;
            let prefix = prefix.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/bgp/routes/realtime", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("prefix", &prefix))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_bgp_routes_realtime",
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
