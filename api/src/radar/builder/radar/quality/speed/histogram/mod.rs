use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_quality_speed_histogram`]
    ///
    ///[`Client::radar_get_quality_speed_histogram`]: crate::Client::radar_get_quality_speed_histogram
    #[derive(Debug, Clone)]
    pub struct RadarGetQualitySpeedHistogram<'a> {
        client: &'a crate::Client,
        asn: Result<::std::vec::Vec<::std::string::String>, String>,
        bucket_size: Result<i64, String>,
        continent: Result<::std::vec::Vec<::std::string::String>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        format: Result<types::RadarGetQualitySpeedHistogramFormat, String>,
        location: Result<::std::vec::Vec<::std::string::String>, String>,
        metric_group: Result<types::RadarGetQualitySpeedHistogramMetricGroup, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
    }
    impl<'a> RadarGetQualitySpeedHistogram<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                asn: Err("asn was not initialized".to_string()),
                bucket_size: Err("bucket_size was not initialized".to_string()),
                continent: Err("continent was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                metric_group: Err("metric_group was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
            }
        }

        pub fn asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . asn = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for asn failed" . to_string ()) ;
            self
        }

        pub fn bucket_size<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.bucket_size = value
                .try_into()
                .map_err(|_| "conversion to `i64` for bucket_size failed".to_string());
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

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetQualitySpeedHistogramFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetQualitySpeedHistogramFormat` for format failed".to_string()
            });
            self
        }

        pub fn location<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . location = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for location failed" . to_string ()) ;
            self
        }

        pub fn metric_group<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetQualitySpeedHistogramMetricGroup>,
        {
            self . metric_group = value . try_into () . map_err (| _ | "conversion to `RadarGetQualitySpeedHistogramMetricGroup` for metric_group failed" . to_string ()) ;
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for name failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/quality/speed/histogram`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                asn,
                bucket_size,
                continent,
                date_end,
                format,
                location,
                metric_group,
                name,
            } = self;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let bucket_size = bucket_size.map_err(Error::InvalidRequest)?;
            let continent = continent.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let metric_group = metric_group.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/quality/speed/histogram", client.baseurl,);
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
                    "bucketSize",
                    &bucket_size,
                ))
                .query(&progenitor_client::QueryParam::new("continent", &continent))
                .query(&progenitor_client::QueryParam::new("dateEnd", &date_end))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new(
                    "metricGroup",
                    &metric_group,
                ))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_quality_speed_histogram",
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
