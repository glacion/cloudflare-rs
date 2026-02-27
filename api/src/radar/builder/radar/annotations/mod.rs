use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_annotations`]
    ///
    ///[`Client::radar_get_annotations`]: crate::Client::radar_get_annotations
    #[derive(Debug, Clone)]
    pub struct RadarGetAnnotations<'a> {
        client: &'a crate::Client,
        asn: Result<i64, String>,
        data_source: Result<types::RadarGetAnnotationsDataSource, String>,
        date_end: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        date_range: Result<types::RadarGetAnnotationsDateRange, String>,
        date_start: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        event_type: Result<types::RadarGetAnnotationsEventType, String>,
        format: Result<types::RadarGetAnnotationsFormat, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        location: Result<types::RadarGetAnnotationsLocation, String>,
        offset: Result<u64, String>,
        origin: Result<types::RadarGetAnnotationsOrigin, String>,
    }
    impl<'a> RadarGetAnnotations<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                asn: Err("asn was not initialized".to_string()),
                data_source: Err("data_source was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                event_type: Err("event_type was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                offset: Err("offset was not initialized".to_string()),
                origin: Err("origin was not initialized".to_string()),
            }
        }

        pub fn asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.asn = value
                .try_into()
                .map_err(|_| "conversion to `i64` for asn failed".to_string());
            self
        }

        pub fn data_source<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAnnotationsDataSource>,
        {
            self.data_source = value.try_into().map_err(|_| {
                "conversion to `RadarGetAnnotationsDataSource` for data_source failed".to_string()
            });
            self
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
            V: std::convert::TryInto<types::RadarGetAnnotationsDateRange>,
        {
            self.date_range = value.try_into().map_err(|_| {
                "conversion to `RadarGetAnnotationsDateRange` for date_range failed".to_string()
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

        pub fn event_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAnnotationsEventType>,
        {
            self.event_type = value.try_into().map_err(|_| {
                "conversion to `RadarGetAnnotationsEventType` for event_type failed".to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAnnotationsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetAnnotationsFormat` for format failed".to_string()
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
            V: std::convert::TryInto<types::RadarGetAnnotationsLocation>,
        {
            self.location = value.try_into().map_err(|_| {
                "conversion to `RadarGetAnnotationsLocation` for location failed".to_string()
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

        pub fn origin<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAnnotationsOrigin>,
        {
            self.origin = value.try_into().map_err(|_| {
                "conversion to `RadarGetAnnotationsOrigin` for origin failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/annotations`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                asn,
                data_source,
                date_end,
                date_range,
                date_start,
                event_type,
                format,
                limit,
                location,
                offset,
                origin,
            } = self;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let data_source = data_source.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let event_type = event_type.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let offset = offset.map_err(Error::InvalidRequest)?;
            let origin = origin.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/annotations", client.baseurl,);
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
                    "dataSource",
                    &data_source,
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
                .query(&progenitor_client::QueryParam::new(
                    "eventType",
                    &event_type,
                ))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("offset", &offset))
                .query(&progenitor_client::QueryParam::new("origin", &origin))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_annotations",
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

mod outages;

pub use outages::*;
