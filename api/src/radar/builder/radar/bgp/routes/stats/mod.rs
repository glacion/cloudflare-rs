use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_bgp_routes_stats`]
    ///
    ///[`Client::radar_get_bgp_routes_stats`]: crate::Client::radar_get_bgp_routes_stats
    #[derive(Debug, Clone)]
    pub struct RadarGetBgpRoutesStats<'a> {
        client: &'a crate::Client,
        asn: Result<i64, String>,
        format: Result<types::RadarGetBgpRoutesStatsFormat, String>,
        location: Result<types::RadarGetBgpRoutesStatsLocation, String>,
    }
    impl<'a> RadarGetBgpRoutesStats<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                asn: Err("asn was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
            }
        }

        pub fn asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.asn = value
                .try_into()
                .map_err(|_| "conversion to `i64` for asn failed".to_string());
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpRoutesStatsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpRoutesStatsFormat` for format failed".to_string()
            });
            self
        }

        pub fn location<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpRoutesStatsLocation>,
        {
            self.location = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpRoutesStatsLocation` for location failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/bgp/routes/stats`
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
                location,
            } = self;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/bgp/routes/stats", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("location", &location))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_bgp_routes_stats",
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
