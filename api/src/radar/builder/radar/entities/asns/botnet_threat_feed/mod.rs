use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_as_botnet_threat_feed`]
    ///
    ///[`Client::radar_get_as_botnet_threat_feed`]: crate::Client::radar_get_as_botnet_threat_feed
    #[derive(Debug, Clone)]
    pub struct RadarGetAsBotnetThreatFeed<'a> {
        client: &'a crate::Client,
        asn: Result<::std::vec::Vec<::std::string::String>, String>,
        compare_date_range: Result<types::RadarGetAsBotnetThreatFeedCompareDateRange, String>,
        date: Result<::chrono::naive::NaiveDate, String>,
        format: Result<types::RadarGetAsBotnetThreatFeedFormat, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        location: Result<types::RadarGetAsBotnetThreatFeedLocation, String>,
        metric: Result<types::RadarGetAsBotnetThreatFeedMetric, String>,
        offset: Result<u64, String>,
        sort_order: Result<types::RadarGetAsBotnetThreatFeedSortOrder, String>,
    }
    impl<'a> RadarGetAsBotnetThreatFeed<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                asn: Err("asn was not initialized".to_string()),
                compare_date_range: Err("compare_date_range was not initialized".to_string()),
                date: Err("date was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                metric: Err("metric was not initialized".to_string()),
                offset: Err("offset was not initialized".to_string()),
                sort_order: Err("sort_order was not initialized".to_string()),
            }
        }

        pub fn asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . asn = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for asn failed" . to_string ()) ;
            self
        }

        pub fn compare_date_range<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAsBotnetThreatFeedCompareDateRange>,
        {
            self . compare_date_range = value . try_into () . map_err (| _ | "conversion to `RadarGetAsBotnetThreatFeedCompareDateRange` for compare_date_range failed" . to_string ()) ;
            self
        }

        pub fn date<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::naive::NaiveDate>,
        {
            self.date = value.try_into().map_err(|_| {
                "conversion to `:: chrono :: naive :: NaiveDate` for date failed".to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAsBotnetThreatFeedFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetAsBotnetThreatFeedFormat` for format failed".to_string()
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
            V: std::convert::TryInto<types::RadarGetAsBotnetThreatFeedLocation>,
        {
            self.location = value.try_into().map_err(|_| {
                "conversion to `RadarGetAsBotnetThreatFeedLocation` for location failed".to_string()
            });
            self
        }

        pub fn metric<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAsBotnetThreatFeedMetric>,
        {
            self.metric = value.try_into().map_err(|_| {
                "conversion to `RadarGetAsBotnetThreatFeedMetric` for metric failed".to_string()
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

        pub fn sort_order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAsBotnetThreatFeedSortOrder>,
        {
            self.sort_order = value.try_into().map_err(|_| {
                "conversion to `RadarGetAsBotnetThreatFeedSortOrder` for sort_order failed"
                    .to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/entities/asns/botnet_threat_feed`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                asn,
                compare_date_range,
                date,
                format,
                limit,
                location,
                metric,
                offset,
                sort_order,
            } = self;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let compare_date_range = compare_date_range.map_err(Error::InvalidRequest)?;
            let date = date.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let metric = metric.map_err(Error::InvalidRequest)?;
            let offset = offset.map_err(Error::InvalidRequest)?;
            let sort_order = sort_order.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/entities/asns/botnet_threat_feed", client.baseurl,);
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
                    "compareDateRange",
                    &compare_date_range,
                ))
                .query(&progenitor_client::QueryParam::new("date", &date))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("metric", &metric))
                .query(&progenitor_client::QueryParam::new("offset", &offset))
                .query(&progenitor_client::QueryParam::new(
                    "sortOrder",
                    &sort_order,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_as_botnet_threat_feed",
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
