use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_traffic_anomalies_top`]
    ///
    ///[`Client::radar_get_traffic_anomalies_top`]: crate::Client::radar_get_traffic_anomalies_top
    #[derive(Debug, Clone)]
    pub struct RadarGetTrafficAnomaliesTop<'a> {
        client: &'a crate::Client,
        date_end: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        date_range: Result<types::RadarGetTrafficAnomaliesTopDateRange, String>,
        date_start: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        format: Result<types::RadarGetTrafficAnomaliesTopFormat, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        status: Result<types::RadarGetTrafficAnomaliesTopStatus, String>,
    }
    impl<'a> RadarGetTrafficAnomaliesTop<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                status: Err("status was not initialized".to_string()),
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
            V: std::convert::TryInto<types::RadarGetTrafficAnomaliesTopDateRange>,
        {
            self.date_range = value.try_into().map_err(|_| {
                "conversion to `RadarGetTrafficAnomaliesTopDateRange` for date_range failed"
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

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetTrafficAnomaliesTopFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetTrafficAnomaliesTopFormat` for format failed".to_string()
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

        pub fn status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetTrafficAnomaliesTopStatus>,
        {
            self.status = value.try_into().map_err(|_| {
                "conversion to `RadarGetTrafficAnomaliesTopStatus` for status failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/traffic_anomalies/locations`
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
                format,
                limit,
                status,
            } = self;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let status = status.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/traffic_anomalies/locations", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("status", &status))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_traffic_anomalies_top",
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
