use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::radar_get_ai_bots_summary`]
    ///
    ///[`Client::radar_get_ai_bots_summary`]: crate::Client::radar_get_ai_bots_summary
    #[derive(Debug, Clone)]
    pub struct RadarGetAiBotsSummary<'a> {
        client: &'a crate::Client,
        dimension: Result<types::RadarGetAiBotsSummaryDimension, String>,
        asn: Result<::std::vec::Vec<::std::string::String>, String>,
        content_type: Result<::std::vec::Vec<types::RadarGetAiBotsSummaryContentTypeItem>, String>,
        continent: Result<::std::vec::Vec<::std::string::String>, String>,
        crawl_purpose:
            Result<::std::vec::Vec<types::RadarGetAiBotsSummaryCrawlPurposeItem>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<::std::vec::Vec<types::RadarGetAiBotsSummaryDateRangeItem>, String>,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        format: Result<types::RadarGetAiBotsSummaryFormat, String>,
        industry: Result<::std::vec::Vec<types::RadarGetAiBotsSummaryIndustryItem>, String>,
        limit_per_group: Result<i64, String>,
        location: Result<::std::vec::Vec<::std::string::String>, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        user_agent: Result<::std::vec::Vec<types::RadarGetAiBotsSummaryUserAgentItem>, String>,
        vertical: Result<::std::vec::Vec<types::RadarGetAiBotsSummaryVerticalItem>, String>,
    }
    impl<'a> RadarGetAiBotsSummary<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                dimension: Err("dimension was not initialized".to_string()),
                asn: Err("asn was not initialized".to_string()),
                content_type: Err("content_type was not initialized".to_string()),
                continent: Err("continent was not initialized".to_string()),
                crawl_purpose: Err("crawl_purpose was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                industry: Err("industry was not initialized".to_string()),
                limit_per_group: Err("limit_per_group was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                user_agent: Err("user_agent was not initialized".to_string()),
                vertical: Err("vertical was not initialized".to_string()),
            }
        }

        pub fn dimension<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAiBotsSummaryDimension>,
        {
            self.dimension = value.try_into().map_err(|_| {
                "conversion to `RadarGetAiBotsSummaryDimension` for dimension failed".to_string()
            });
            self
        }

        pub fn asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . asn = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for asn failed" . to_string ()) ;
            self
        }

        pub fn content_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetAiBotsSummaryContentTypeItem>>,
        {
            self . content_type = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAiBotsSummaryContentTypeItem >` for content_type failed" . to_string ()) ;
            self
        }

        pub fn continent<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . continent = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for continent failed" . to_string ()) ;
            self
        }

        pub fn crawl_purpose<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetAiBotsSummaryCrawlPurposeItem>>,
        {
            self . crawl_purpose = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAiBotsSummaryCrawlPurposeItem >` for crawl_purpose failed" . to_string ()) ;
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
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetAiBotsSummaryDateRangeItem>>,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAiBotsSummaryDateRangeItem >` for date_range failed" . to_string ()) ;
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
            V: std::convert::TryInto<types::RadarGetAiBotsSummaryFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetAiBotsSummaryFormat` for format failed".to_string()
            });
            self
        }

        pub fn industry<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetAiBotsSummaryIndustryItem>>,
        {
            self . industry = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAiBotsSummaryIndustryItem >` for industry failed" . to_string ()) ;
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

        pub fn user_agent<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetAiBotsSummaryUserAgentItem>>,
        {
            self . user_agent = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAiBotsSummaryUserAgentItem >` for user_agent failed" . to_string ()) ;
            self
        }

        pub fn vertical<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetAiBotsSummaryVerticalItem>>,
        {
            self . vertical = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAiBotsSummaryVerticalItem >` for vertical failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/ai/bots/summary/{dimension}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                dimension,
                asn,
                content_type,
                continent,
                crawl_purpose,
                date_end,
                date_range,
                date_start,
                format,
                industry,
                limit_per_group,
                location,
                name,
                user_agent,
                vertical,
            } = self;
            let dimension = dimension.map_err(Error::InvalidRequest)?;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let content_type = content_type.map_err(Error::InvalidRequest)?;
            let continent = continent.map_err(Error::InvalidRequest)?;
            let crawl_purpose = crawl_purpose.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let industry = industry.map_err(Error::InvalidRequest)?;
            let limit_per_group = limit_per_group.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let user_agent = user_agent.map_err(Error::InvalidRequest)?;
            let vertical = vertical.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/ai/bots/summary/{}",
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
                .query(&progenitor_client::QueryParam::new("asn", &asn))
                .query(&progenitor_client::QueryParam::new(
                    "contentType",
                    &content_type,
                ))
                .query(&progenitor_client::QueryParam::new("continent", &continent))
                .query(&progenitor_client::QueryParam::new(
                    "crawlPurpose",
                    &crawl_purpose,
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
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new(
                    "userAgent",
                    &user_agent,
                ))
                .query(&progenitor_client::QueryParam::new("vertical", &vertical))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_ai_bots_summary",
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
