use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_ranking_top_domains`]
    ///
    ///[`Client::radar_get_ranking_top_domains`]: crate::Client::radar_get_ranking_top_domains
    #[derive(Debug, Clone)]
    pub struct RadarGetRankingTopDomains<'a> {
        client: &'a crate::Client,
        date: Result<::std::vec::Vec<::chrono::naive::NaiveDate>, String>,
        domain_category:
            Result<::std::vec::Vec<types::RadarGetRankingTopDomainsDomainCategoryItem>, String>,
        format: Result<types::RadarGetRankingTopDomainsFormat, String>,
        limit: Result<i64, String>,
        location: Result<::std::vec::Vec<::std::string::String>, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        ranking_type: Result<types::RadarGetRankingTopDomainsRankingType, String>,
    }
    impl<'a> RadarGetRankingTopDomains<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                date: Err("date was not initialized".to_string()),
                domain_category: Err("domain_category was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                ranking_type: Err("ranking_type was not initialized".to_string()),
            }
        }

        pub fn date<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::chrono::naive::NaiveDate>>,
        {
            self . date = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: chrono :: naive :: NaiveDate >` for date failed" . to_string ()) ;
            self
        }

        pub fn domain_category<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetRankingTopDomainsDomainCategoryItem>,
            >,
        {
            self . domain_category = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetRankingTopDomainsDomainCategoryItem >` for domain_category failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetRankingTopDomainsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetRankingTopDomainsFormat` for format failed".to_string()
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

        pub fn location<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . location = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for location failed" . to_string ()) ;
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for name failed" . to_string ()) ;
            self
        }

        pub fn ranking_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetRankingTopDomainsRankingType>,
        {
            self.ranking_type = value.try_into().map_err(|_| {
                "conversion to `RadarGetRankingTopDomainsRankingType` for ranking_type failed"
                    .to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/ranking/top`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                date,
                domain_category,
                format,
                limit,
                location,
                name,
                ranking_type,
            } = self;
            let date = date.map_err(Error::InvalidRequest)?;
            let domain_category = domain_category.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let ranking_type = ranking_type.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/ranking/top", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("date", &date))
                .query(&progenitor_client::QueryParam::new(
                    "domainCategory",
                    &domain_category,
                ))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new(
                    "rankingType",
                    &ranking_type,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_ranking_top_domains",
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
