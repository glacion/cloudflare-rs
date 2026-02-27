use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_attacks_layer3_timeseries_by_bytes`]
    ///
    ///[`Client::radar_get_attacks_layer3_timeseries_by_bytes`]: crate::Client::radar_get_attacks_layer3_timeseries_by_bytes
    #[derive(Debug, Clone)]
    pub struct RadarGetAttacksLayer3TimeseriesByBytes<'a> {
        client: &'a crate::Client,
        agg_interval: Result<types::RadarGetAttacksLayer3TimeseriesByBytesAggInterval, String>,
        asn: Result<::std::vec::Vec<::std::string::String>, String>,
        continent: Result<::std::vec::Vec<::std::string::String>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<
            ::std::vec::Vec<types::RadarGetAttacksLayer3TimeseriesByBytesDateRangeItem>,
            String,
        >,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        direction: Result<types::RadarGetAttacksLayer3TimeseriesByBytesDirection, String>,
        format: Result<types::RadarGetAttacksLayer3TimeseriesByBytesFormat, String>,
        ip_version: Result<
            ::std::vec::Vec<types::RadarGetAttacksLayer3TimeseriesByBytesIpVersionItem>,
            String,
        >,
        location: Result<::std::vec::Vec<::std::string::String>, String>,
        metric: Result<types::RadarGetAttacksLayer3TimeseriesByBytesMetric, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        normalization: Result<types::RadarGetAttacksLayer3TimeseriesByBytesNormalization, String>,
        protocol: Result<
            ::std::vec::Vec<types::RadarGetAttacksLayer3TimeseriesByBytesProtocolItem>,
            String,
        >,
    }
    impl<'a> RadarGetAttacksLayer3TimeseriesByBytes<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                agg_interval: Err("agg_interval was not initialized".to_string()),
                asn: Err("asn was not initialized".to_string()),
                continent: Err("continent was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                direction: Err("direction was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                ip_version: Err("ip_version was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                metric: Err("metric was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                normalization: Err("normalization was not initialized".to_string()),
                protocol: Err("protocol was not initialized".to_string()),
            }
        }

        pub fn agg_interval<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAttacksLayer3TimeseriesByBytesAggInterval>,
        {
            self . agg_interval = value . try_into () . map_err (| _ | "conversion to `RadarGetAttacksLayer3TimeseriesByBytesAggInterval` for agg_interval failed" . to_string ()) ;
            self
        }

        pub fn asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . asn = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for asn failed" . to_string ()) ;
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
                ::std::vec::Vec<types::RadarGetAttacksLayer3TimeseriesByBytesDateRangeItem>,
            >,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer3TimeseriesByBytesDateRangeItem >` for date_range failed" . to_string ()) ;
            self
        }

        pub fn date_start<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>>,
        {
            self . date_start = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: chrono :: DateTime < :: chrono :: offset :: Utc > >` for date_start failed" . to_string ()) ;
            self
        }

        pub fn direction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAttacksLayer3TimeseriesByBytesDirection>,
        {
            self . direction = value . try_into () . map_err (| _ | "conversion to `RadarGetAttacksLayer3TimeseriesByBytesDirection` for direction failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAttacksLayer3TimeseriesByBytesFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetAttacksLayer3TimeseriesByBytesFormat` for format failed"
                    .to_string()
            });
            self
        }

        pub fn ip_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetAttacksLayer3TimeseriesByBytesIpVersionItem>,
            >,
        {
            self . ip_version = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer3TimeseriesByBytesIpVersionItem >` for ip_version failed" . to_string ()) ;
            self
        }

        pub fn location<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . location = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for location failed" . to_string ()) ;
            self
        }

        pub fn metric<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAttacksLayer3TimeseriesByBytesMetric>,
        {
            self.metric = value.try_into().map_err(|_| {
                "conversion to `RadarGetAttacksLayer3TimeseriesByBytesMetric` for metric failed"
                    .to_string()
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

        pub fn normalization<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAttacksLayer3TimeseriesByBytesNormalization>,
        {
            self . normalization = value . try_into () . map_err (| _ | "conversion to `RadarGetAttacksLayer3TimeseriesByBytesNormalization` for normalization failed" . to_string ()) ;
            self
        }

        pub fn protocol<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetAttacksLayer3TimeseriesByBytesProtocolItem>,
            >,
        {
            self . protocol = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer3TimeseriesByBytesProtocolItem >` for protocol failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/attacks/layer3/timeseries`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                agg_interval,
                asn,
                continent,
                date_end,
                date_range,
                date_start,
                direction,
                format,
                ip_version,
                location,
                metric,
                name,
                normalization,
                protocol,
            } = self;
            let agg_interval = agg_interval.map_err(Error::InvalidRequest)?;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let continent = continent.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let direction = direction.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let ip_version = ip_version.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let metric = metric.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let normalization = normalization.map_err(Error::InvalidRequest)?;
            let protocol = protocol.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/attacks/layer3/timeseries", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("direction", &direction))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new(
                    "ipVersion",
                    &ip_version,
                ))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("metric", &metric))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new(
                    "normalization",
                    &normalization,
                ))
                .query(&progenitor_client::QueryParam::new("protocol", &protocol))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_attacks_layer3_timeseries_by_bytes",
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
