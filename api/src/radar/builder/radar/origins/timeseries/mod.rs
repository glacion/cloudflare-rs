use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_origins_timeseries`]
    ///
    ///[`Client::radar_get_origins_timeseries`]: crate::Client::radar_get_origins_timeseries
    #[derive(Debug, Clone)]
    pub struct RadarGetOriginsTimeseries<'a> {
        client: &'a crate::Client,
        agg_interval: Result<types::RadarGetOriginsTimeseriesAggInterval, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<::std::vec::Vec<types::RadarGetOriginsTimeseriesDateRangeItem>, String>,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        format: Result<types::RadarGetOriginsTimeseriesFormat, String>,
        metric: Result<types::RadarGetOriginsTimeseriesMetric, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        origin: Result<::std::vec::Vec<types::RadarGetOriginsTimeseriesOriginItem>, String>,
        region: Result<::std::vec::Vec<types::RadarGetOriginsTimeseriesRegionItem>, String>,
    }
    impl<'a> RadarGetOriginsTimeseries<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                agg_interval: Err("agg_interval was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                metric: Err("metric was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                origin: Err("origin was not initialized".to_string()),
                region: Err("region was not initialized".to_string()),
            }
        }

        pub fn agg_interval<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetOriginsTimeseriesAggInterval>,
        {
            self.agg_interval = value.try_into().map_err(|_| {
                "conversion to `RadarGetOriginsTimeseriesAggInterval` for agg_interval failed"
                    .to_string()
            });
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
                ::std::vec::Vec<types::RadarGetOriginsTimeseriesDateRangeItem>,
            >,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetOriginsTimeseriesDateRangeItem >` for date_range failed" . to_string ()) ;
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
            V: std::convert::TryInto<types::RadarGetOriginsTimeseriesFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetOriginsTimeseriesFormat` for format failed".to_string()
            });
            self
        }

        pub fn metric<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetOriginsTimeseriesMetric>,
        {
            self.metric = value.try_into().map_err(|_| {
                "conversion to `RadarGetOriginsTimeseriesMetric` for metric failed".to_string()
            });
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for name failed" . to_string ()) ;
            self
        }

        pub fn origin<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetOriginsTimeseriesOriginItem>>,
        {
            self . origin = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetOriginsTimeseriesOriginItem >` for origin failed" . to_string ()) ;
            self
        }

        pub fn region<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetOriginsTimeseriesRegionItem>>,
        {
            self . region = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetOriginsTimeseriesRegionItem >` for region failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/origins/timeseries`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                agg_interval,
                date_end,
                date_range,
                date_start,
                format,
                metric,
                name,
                origin,
                region,
            } = self;
            let agg_interval = agg_interval.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let metric = metric.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let origin = origin.map_err(Error::InvalidRequest)?;
            let region = region.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/origins/timeseries", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("metric", &metric))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new("origin", &origin))
                .query(&progenitor_client::QueryParam::new("region", &region))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_origins_timeseries",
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
