use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_search_global`]
    ///
    ///[`Client::radar_get_search_global`]: crate::Client::radar_get_search_global
    #[derive(Debug, Clone)]
    pub struct RadarGetSearchGlobal<'a> {
        client: &'a crate::Client,
        exclude: Result<::std::vec::Vec<types::RadarGetSearchGlobalExcludeItem>, String>,
        format: Result<types::RadarGetSearchGlobalFormat, String>,
        include: Result<::std::vec::Vec<types::RadarGetSearchGlobalIncludeItem>, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        limit_per_group: Result<f64, String>,
        query: Result<::std::string::String, String>,
    }
    impl<'a> RadarGetSearchGlobal<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                exclude: Err("exclude was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                include: Err("include was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                limit_per_group: Err("limit_per_group was not initialized".to_string()),
                query: Err("query was not initialized".to_string()),
            }
        }

        pub fn exclude<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetSearchGlobalExcludeItem>>,
        {
            self . exclude = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetSearchGlobalExcludeItem >` for exclude failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetSearchGlobalFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetSearchGlobalFormat` for format failed".to_string()
            });
            self
        }

        pub fn include<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetSearchGlobalIncludeItem>>,
        {
            self . include = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetSearchGlobalIncludeItem >` for include failed" . to_string ()) ;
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

        pub fn limit_per_group<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.limit_per_group = value
                .try_into()
                .map_err(|_| "conversion to `f64` for limit_per_group failed".to_string());
            self
        }

        pub fn query<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.query = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for query failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/search/global`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                exclude,
                format,
                include,
                limit,
                limit_per_group,
                query,
            } = self;
            let exclude = exclude.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let include = include.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let limit_per_group = limit_per_group.map_err(Error::InvalidRequest)?;
            let query = query.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/search/global", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("exclude", &exclude))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("include", &include))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new(
                    "limitPerGroup",
                    &limit_per_group,
                ))
                .query(&progenitor_client::QueryParam::new("query", &query))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_search_global",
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
