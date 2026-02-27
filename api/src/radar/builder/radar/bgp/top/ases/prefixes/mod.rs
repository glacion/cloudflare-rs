use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_bgp_top_asns_by_prefixes`]
    ///
    ///[`Client::radar_get_bgp_top_asns_by_prefixes`]: crate::Client::radar_get_bgp_top_asns_by_prefixes
    #[derive(Debug, Clone)]
    pub struct RadarGetBgpTopAsnsByPrefixes<'a> {
        client: &'a crate::Client,
        country: Result<::std::string::String, String>,
        format: Result<types::RadarGetBgpTopAsnsByPrefixesFormat, String>,
        limit: Result<i64, String>,
    }
    impl<'a> RadarGetBgpTopAsnsByPrefixes<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                country: Err("country was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
            }
        }

        pub fn country<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.country = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for country failed".to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpTopAsnsByPrefixesFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpTopAsnsByPrefixesFormat` for format failed".to_string()
            });
            self
        }

        pub fn limit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.limit = value
                .try_into()
                .map_err(|_| "conversion to `i64` for limit failed".to_string());
            self
        }

        ///Sends a `GET` request to `/radar/bgp/top/ases/prefixes`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                country,
                format,
                limit,
            } = self;
            let country = country.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/bgp/top/ases/prefixes", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("country", &country))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_bgp_top_asns_by_prefixes",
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
