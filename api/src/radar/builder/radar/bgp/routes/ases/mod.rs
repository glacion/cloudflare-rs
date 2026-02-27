use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_bgp_routes_asns`]
    ///
    ///[`Client::radar_get_bgp_routes_asns`]: crate::Client::radar_get_bgp_routes_asns
    #[derive(Debug, Clone)]
    pub struct RadarGetBgpRoutesAsns<'a> {
        client: &'a crate::Client,
        format: Result<types::RadarGetBgpRoutesAsnsFormat, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        location: Result<types::RadarGetBgpRoutesAsnsLocation, String>,
        sort_by: Result<types::RadarGetBgpRoutesAsnsSortBy, String>,
        sort_order: Result<types::RadarGetBgpRoutesAsnsSortOrder, String>,
    }
    impl<'a> RadarGetBgpRoutesAsns<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                format: Err("format was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                sort_by: Err("sort_by was not initialized".to_string()),
                sort_order: Err("sort_order was not initialized".to_string()),
            }
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpRoutesAsnsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpRoutesAsnsFormat` for format failed".to_string()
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
            V: std::convert::TryInto<types::RadarGetBgpRoutesAsnsLocation>,
        {
            self.location = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpRoutesAsnsLocation` for location failed".to_string()
            });
            self
        }

        pub fn sort_by<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpRoutesAsnsSortBy>,
        {
            self.sort_by = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpRoutesAsnsSortBy` for sort_by failed".to_string()
            });
            self
        }

        pub fn sort_order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpRoutesAsnsSortOrder>,
        {
            self.sort_order = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpRoutesAsnsSortOrder` for sort_order failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/bgp/routes/ases`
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
                location,
                sort_by,
                sort_order,
            } = self;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let sort_by = sort_by.map_err(Error::InvalidRequest)?;
            let sort_order = sort_order.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/bgp/routes/ases", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("sortBy", &sort_by))
                .query(&progenitor_client::QueryParam::new(
                    "sortOrder",
                    &sort_order,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_bgp_routes_asns",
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
