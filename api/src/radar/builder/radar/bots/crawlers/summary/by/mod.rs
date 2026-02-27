use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_crawlers_summary`]
    ///
    ///[`Client::radar_get_crawlers_summary`]: crate::Client::radar_get_crawlers_summary
    #[derive(Debug, Clone)]
    pub struct RadarGetCrawlersSummary<'a> {
        client: &'a crate::Client,
        dimension: Result<types::RadarGetCrawlersSummaryDimension, String>,
        bot_operator:
            Result<::std::vec::Vec<types::RadarGetCrawlersSummaryBotOperatorItem>, String>,
        client_type: Result<::std::vec::Vec<types::RadarGetCrawlersSummaryClientTypeItem>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<::std::vec::Vec<types::RadarGetCrawlersSummaryDateRangeItem>, String>,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        format: Result<types::RadarGetCrawlersSummaryFormat, String>,
        industry: Result<::std::vec::Vec<types::RadarGetCrawlersSummaryIndustryItem>, String>,
        limit_per_group: Result<i64, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        vertical: Result<::std::vec::Vec<types::RadarGetCrawlersSummaryVerticalItem>, String>,
    }
    impl<'a> RadarGetCrawlersSummary<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                dimension: Err("dimension was not initialized".to_string()),
                bot_operator: Err("bot_operator was not initialized".to_string()),
                client_type: Err("client_type was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                industry: Err("industry was not initialized".to_string()),
                limit_per_group: Err("limit_per_group was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                vertical: Err("vertical was not initialized".to_string()),
            }
        }

        pub fn dimension<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetCrawlersSummaryDimension>,
        {
            self.dimension = value.try_into().map_err(|_| {
                "conversion to `RadarGetCrawlersSummaryDimension` for dimension failed".to_string()
            });
            self
        }

        pub fn bot_operator<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetCrawlersSummaryBotOperatorItem>,
            >,
        {
            self . bot_operator = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCrawlersSummaryBotOperatorItem >` for bot_operator failed" . to_string ()) ;
            self
        }

        pub fn client_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCrawlersSummaryClientTypeItem>>,
        {
            self . client_type = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCrawlersSummaryClientTypeItem >` for client_type failed" . to_string ()) ;
            self
        }

        pub fn date_end<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>>,
        {
            self . date_end = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: chrono :: DateTime < :: chrono :: offset :: Utc > >` for date_end failed" . to_string ()) ;
            self
        }

        pub fn date_range<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCrawlersSummaryDateRangeItem>>,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCrawlersSummaryDateRangeItem >` for date_range failed" . to_string ()) ;
            self
        }

        pub fn date_start<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>>,
        {
            self . date_start = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: chrono :: DateTime < :: chrono :: offset :: Utc > >` for date_start failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetCrawlersSummaryFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetCrawlersSummaryFormat` for format failed".to_string()
            });
            self
        }

        pub fn industry<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCrawlersSummaryIndustryItem>>,
        {
            self . industry = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCrawlersSummaryIndustryItem >` for industry failed" . to_string ()) ;
            self
        }

        pub fn limit_per_group<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.limit_per_group = value
                .try_into()
                .map_err(|_| "conversion to `i64` for limit_per_group failed".to_string());
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for name failed" . to_string ()) ;
            self
        }

        pub fn vertical<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCrawlersSummaryVerticalItem>>,
        {
            self . vertical = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCrawlersSummaryVerticalItem >` for vertical failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/bots/crawlers/summary/{dimension}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                dimension,
                bot_operator,
                client_type,
                date_end,
                date_range,
                date_start,
                format,
                industry,
                limit_per_group,
                name,
                vertical,
            } = self;
            let dimension = dimension.map_err(Error::InvalidRequest)?;
            let bot_operator = bot_operator.map_err(Error::InvalidRequest)?;
            let client_type = client_type.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let industry = industry.map_err(Error::InvalidRequest)?;
            let limit_per_group = limit_per_group.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let vertical = vertical.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/bots/crawlers/summary/{}",
                client.baseurl,
                encode_path(&dimension.to_string()),
            );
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
                .query(&progenitor_client::QueryParam::new(
                    "botOperator",
                    &bot_operator,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "clientType",
                    &client_type,
                ))
                .query(&progenitor_client::QueryParam::new("dateEnd", &date_end))
                .query(&progenitor_client::QueryParam::new(
                    "dateRange",
                    &date_range,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "dateStart",
                    &date_start,
                ))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("industry", &industry))
                .query(&progenitor_client::QueryParam::new(
                    "limitPerGroup",
                    &limit_per_group,
                ))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new("vertical", &vertical))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_crawlers_summary",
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
