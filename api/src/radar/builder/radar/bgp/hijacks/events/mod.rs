use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_bgp_hijacks_events`]
    ///
    ///[`Client::radar_get_bgp_hijacks_events`]: crate::Client::radar_get_bgp_hijacks_events
    #[derive(Debug, Clone)]
    pub struct RadarGetBgpHijacksEvents<'a> {
        client: &'a crate::Client,
        date_end: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        date_range: Result<types::RadarGetBgpHijacksEventsDateRange, String>,
        date_start: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        event_id: Result<i64, String>,
        format: Result<types::RadarGetBgpHijacksEventsFormat, String>,
        hijacker_asn: Result<i64, String>,
        involved_asn: Result<i64, String>,
        involved_country: Result<types::RadarGetBgpHijacksEventsInvolvedCountry, String>,
        max_confidence: Result<i64, String>,
        min_confidence: Result<i64, String>,
        page: Result<::std::num::NonZeroU64, String>,
        per_page: Result<::std::num::NonZeroU64, String>,
        prefix: Result<::std::string::String, String>,
        sort_by: Result<types::RadarGetBgpHijacksEventsSortBy, String>,
        sort_order: Result<types::RadarGetBgpHijacksEventsSortOrder, String>,
        victim_asn: Result<i64, String>,
    }
    impl<'a> RadarGetBgpHijacksEvents<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                event_id: Err("event_id was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                hijacker_asn: Err("hijacker_asn was not initialized".to_string()),
                involved_asn: Err("involved_asn was not initialized".to_string()),
                involved_country: Err("involved_country was not initialized".to_string()),
                max_confidence: Err("max_confidence was not initialized".to_string()),
                min_confidence: Err("min_confidence was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                prefix: Err("prefix was not initialized".to_string()),
                sort_by: Err("sort_by was not initialized".to_string()),
                sort_order: Err("sort_order was not initialized".to_string()),
                victim_asn: Err("victim_asn was not initialized".to_string()),
            }
        }

        pub fn date_end<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
        {
            self . date_end = value . try_into () . map_err (| _ | "conversion to `:: chrono :: DateTime < :: chrono :: offset :: Utc >` for date_end failed" . to_string ()) ;
            self
        }

        pub fn date_range<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpHijacksEventsDateRange>,
        {
            self.date_range = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpHijacksEventsDateRange` for date_range failed"
                    .to_string()
            });
            self
        }

        pub fn date_start<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
        {
            self . date_start = value . try_into () . map_err (| _ | "conversion to `:: chrono :: DateTime < :: chrono :: offset :: Utc >` for date_start failed" . to_string ()) ;
            self
        }

        pub fn event_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.event_id = value
                .try_into()
                .map_err(|_| "conversion to `i64` for event_id failed".to_string());
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpHijacksEventsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpHijacksEventsFormat` for format failed".to_string()
            });
            self
        }

        pub fn hijacker_asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.hijacker_asn = value
                .try_into()
                .map_err(|_| "conversion to `i64` for hijacker_asn failed".to_string());
            self
        }

        pub fn involved_asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.involved_asn = value
                .try_into()
                .map_err(|_| "conversion to `i64` for involved_asn failed".to_string());
            self
        }

        pub fn involved_country<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpHijacksEventsInvolvedCountry>,
        {
            self . involved_country = value . try_into () . map_err (| _ | "conversion to `RadarGetBgpHijacksEventsInvolvedCountry` for involved_country failed" . to_string ()) ;
            self
        }

        pub fn max_confidence<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.max_confidence = value
                .try_into()
                .map_err(|_| "conversion to `i64` for max_confidence failed".to_string());
            self
        }

        pub fn min_confidence<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.min_confidence = value
                .try_into()
                .map_err(|_| "conversion to `i64` for min_confidence failed".to_string());
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::num::NonZeroU64>,
        {
            self.page = value.try_into().map_err(|_| {
                "conversion to `:: std :: num :: NonZeroU64` for page failed".to_string()
            });
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::num::NonZeroU64>,
        {
            self.per_page = value.try_into().map_err(|_| {
                "conversion to `:: std :: num :: NonZeroU64` for per_page failed".to_string()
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

        pub fn sort_by<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpHijacksEventsSortBy>,
        {
            self.sort_by = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpHijacksEventsSortBy` for sort_by failed".to_string()
            });
            self
        }

        pub fn sort_order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpHijacksEventsSortOrder>,
        {
            self.sort_order = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpHijacksEventsSortOrder` for sort_order failed"
                    .to_string()
            });
            self
        }

        pub fn victim_asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.victim_asn = value
                .try_into()
                .map_err(|_| "conversion to `i64` for victim_asn failed".to_string());
            self
        }

        ///Sends a `GET` request to `/radar/bgp/hijacks/events`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                date_end,
                date_range,
                date_start,
                event_id,
                format,
                hijacker_asn,
                involved_asn,
                involved_country,
                max_confidence,
                min_confidence,
                page,
                per_page,
                prefix,
                sort_by,
                sort_order,
                victim_asn,
            } = self;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let event_id = event_id.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let hijacker_asn = hijacker_asn.map_err(Error::InvalidRequest)?;
            let involved_asn = involved_asn.map_err(Error::InvalidRequest)?;
            let involved_country = involved_country.map_err(Error::InvalidRequest)?;
            let max_confidence = max_confidence.map_err(Error::InvalidRequest)?;
            let min_confidence = min_confidence.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let prefix = prefix.map_err(Error::InvalidRequest)?;
            let sort_by = sort_by.map_err(Error::InvalidRequest)?;
            let sort_order = sort_order.map_err(Error::InvalidRequest)?;
            let victim_asn = victim_asn.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/bgp/hijacks/events", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("dateEnd", &date_end))
                .query(&progenitor_client::QueryParam::new(
                    "dateRange",
                    &date_range,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "dateStart",
                    &date_start,
                ))
                .query(&progenitor_client::QueryParam::new("eventId", &event_id))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new(
                    "hijackerAsn",
                    &hijacker_asn,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "involvedAsn",
                    &involved_asn,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "involvedCountry",
                    &involved_country,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "maxConfidence",
                    &max_confidence,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "minConfidence",
                    &min_confidence,
                ))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("prefix", &prefix))
                .query(&progenitor_client::QueryParam::new("sortBy", &sort_by))
                .query(&progenitor_client::QueryParam::new(
                    "sortOrder",
                    &sort_order,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "victimAsn",
                    &victim_asn,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_bgp_hijacks_events",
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
