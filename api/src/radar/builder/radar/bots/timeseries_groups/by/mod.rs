use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_bots_timeseries_group`]
    ///
    ///[`Client::radar_get_bots_timeseries_group`]: crate::Client::radar_get_bots_timeseries_group
    #[derive(Debug, Clone)]
    pub struct RadarGetBotsTimeseriesGroup<'a> {
        client: &'a crate::Client,
        dimension: Result<types::RadarGetBotsTimeseriesGroupDimension, String>,
        agg_interval: Result<types::RadarGetBotsTimeseriesGroupAggInterval, String>,
        asn: Result<::std::vec::Vec<::std::string::String>, String>,
        bot: Result<::std::vec::Vec<types::RadarGetBotsTimeseriesGroupBotItem>, String>,
        bot_category:
            Result<::std::vec::Vec<types::RadarGetBotsTimeseriesGroupBotCategoryItem>, String>,
        bot_kind: Result<::std::vec::Vec<types::RadarGetBotsTimeseriesGroupBotKindItem>, String>,
        bot_operator:
            Result<::std::vec::Vec<types::RadarGetBotsTimeseriesGroupBotOperatorItem>, String>,
        bot_verification_status: Result<
            ::std::vec::Vec<types::RadarGetBotsTimeseriesGroupBotVerificationStatusItem>,
            String,
        >,
        continent: Result<::std::vec::Vec<::std::string::String>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range:
            Result<::std::vec::Vec<types::RadarGetBotsTimeseriesGroupDateRangeItem>, String>,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        format: Result<types::RadarGetBotsTimeseriesGroupFormat, String>,
        limit_per_group: Result<i64, String>,
        location: Result<::std::vec::Vec<::std::string::String>, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
    }
    impl<'a> RadarGetBotsTimeseriesGroup<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                dimension: Err("dimension was not initialized".to_string()),
                agg_interval: Err("agg_interval was not initialized".to_string()),
                asn: Err("asn was not initialized".to_string()),
                bot: Err("bot was not initialized".to_string()),
                bot_category: Err("bot_category was not initialized".to_string()),
                bot_kind: Err("bot_kind was not initialized".to_string()),
                bot_operator: Err("bot_operator was not initialized".to_string()),
                bot_verification_status: Err(
                    "bot_verification_status was not initialized".to_string()
                ),
                continent: Err("continent was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                limit_per_group: Err("limit_per_group was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
            }
        }

        pub fn dimension<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBotsTimeseriesGroupDimension>,
        {
            self.dimension = value.try_into().map_err(|_| {
                "conversion to `RadarGetBotsTimeseriesGroupDimension` for dimension failed"
                    .to_string()
            });
            self
        }

        pub fn agg_interval<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBotsTimeseriesGroupAggInterval>,
        {
            self.agg_interval = value.try_into().map_err(|_| {
                "conversion to `RadarGetBotsTimeseriesGroupAggInterval` for agg_interval failed"
                    .to_string()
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

        pub fn bot<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetBotsTimeseriesGroupBotItem>>,
        {
            self . bot = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetBotsTimeseriesGroupBotItem >` for bot failed" . to_string ()) ;
            self
        }

        pub fn bot_category<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetBotsTimeseriesGroupBotCategoryItem>,
            >,
        {
            self . bot_category = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetBotsTimeseriesGroupBotCategoryItem >` for bot_category failed" . to_string ()) ;
            self
        }

        pub fn bot_kind<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetBotsTimeseriesGroupBotKindItem>,
            >,
        {
            self . bot_kind = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetBotsTimeseriesGroupBotKindItem >` for bot_kind failed" . to_string ()) ;
            self
        }

        pub fn bot_operator<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetBotsTimeseriesGroupBotOperatorItem>,
            >,
        {
            self . bot_operator = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetBotsTimeseriesGroupBotOperatorItem >` for bot_operator failed" . to_string ()) ;
            self
        }

        pub fn bot_verification_status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetBotsTimeseriesGroupBotVerificationStatusItem>,
            >,
        {
            self . bot_verification_status = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetBotsTimeseriesGroupBotVerificationStatusItem >` for bot_verification_status failed" . to_string ()) ;
            self
        }

        pub fn continent<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . continent = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for continent failed" . to_string ()) ;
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
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetBotsTimeseriesGroupDateRangeItem>,
            >,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetBotsTimeseriesGroupDateRangeItem >` for date_range failed" . to_string ()) ;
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
            V: std::convert::TryInto<types::RadarGetBotsTimeseriesGroupFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetBotsTimeseriesGroupFormat` for format failed".to_string()
            });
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

        ///Sends a `GET` request to `/radar/bots/timeseries_groups/{dimension}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                dimension,
                agg_interval,
                asn,
                bot,
                bot_category,
                bot_kind,
                bot_operator,
                bot_verification_status,
                continent,
                date_end,
                date_range,
                date_start,
                format,
                limit_per_group,
                location,
                name,
            } = self;
            let dimension = dimension.map_err(Error::InvalidRequest)?;
            let agg_interval = agg_interval.map_err(Error::InvalidRequest)?;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let bot = bot.map_err(Error::InvalidRequest)?;
            let bot_category = bot_category.map_err(Error::InvalidRequest)?;
            let bot_kind = bot_kind.map_err(Error::InvalidRequest)?;
            let bot_operator = bot_operator.map_err(Error::InvalidRequest)?;
            let bot_verification_status = bot_verification_status.map_err(Error::InvalidRequest)?;
            let continent = continent.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit_per_group = limit_per_group.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/bots/timeseries_groups/{}",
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
                    "aggInterval",
                    &agg_interval,
                ))
                .query(&progenitor_client::QueryParam::new("asn", &asn))
                .query(&progenitor_client::QueryParam::new("bot", &bot))
                .query(&progenitor_client::QueryParam::new(
                    "botCategory",
                    &bot_category,
                ))
                .query(&progenitor_client::QueryParam::new("botKind", &bot_kind))
                .query(&progenitor_client::QueryParam::new(
                    "botOperator",
                    &bot_operator,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "botVerificationStatus",
                    &bot_verification_status,
                ))
                .query(&progenitor_client::QueryParam::new("continent", &continent))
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
                .query(&progenitor_client::QueryParam::new(
                    "limitPerGroup",
                    &limit_per_group,
                ))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_bots_timeseries_group",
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
