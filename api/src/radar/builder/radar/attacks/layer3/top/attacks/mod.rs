use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_attacks_layer3_top_attacks`]
    ///
    ///[`Client::radar_get_attacks_layer3_top_attacks`]: crate::Client::radar_get_attacks_layer3_top_attacks
    #[derive(Debug, Clone)]
    pub struct RadarGetAttacksLayer3TopAttacks<'a> {
        client: &'a crate::Client,
        continent: Result<::std::vec::Vec<::std::string::String>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range:
            Result<::std::vec::Vec<types::RadarGetAttacksLayer3TopAttacksDateRangeItem>, String>,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        format: Result<types::RadarGetAttacksLayer3TopAttacksFormat, String>,
        ip_version:
            Result<::std::vec::Vec<types::RadarGetAttacksLayer3TopAttacksIpVersionItem>, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        limit_direction: Result<types::RadarGetAttacksLayer3TopAttacksLimitDirection, String>,
        limit_per_location: Result<::std::num::NonZeroU64, String>,
        location: Result<::std::vec::Vec<::std::string::String>, String>,
        magnitude: Result<types::RadarGetAttacksLayer3TopAttacksMagnitude, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        normalization: Result<types::RadarGetAttacksLayer3TopAttacksNormalization, String>,
        protocol:
            Result<::std::vec::Vec<types::RadarGetAttacksLayer3TopAttacksProtocolItem>, String>,
    }
    impl<'a> RadarGetAttacksLayer3TopAttacks<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                continent: Err("continent was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                ip_version: Err("ip_version was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                limit_direction: Err("limit_direction was not initialized".to_string()),
                limit_per_location: Err("limit_per_location was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                magnitude: Err("magnitude was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                normalization: Err("normalization was not initialized".to_string()),
                protocol: Err("protocol was not initialized".to_string()),
            }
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
                ::std::vec::Vec<types::RadarGetAttacksLayer3TopAttacksDateRangeItem>,
            >,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer3TopAttacksDateRangeItem >` for date_range failed" . to_string ()) ;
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
            V: std::convert::TryInto<types::RadarGetAttacksLayer3TopAttacksFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetAttacksLayer3TopAttacksFormat` for format failed"
                    .to_string()
            });
            self
        }

        pub fn ip_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetAttacksLayer3TopAttacksIpVersionItem>,
            >,
        {
            self . ip_version = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer3TopAttacksIpVersionItem >` for ip_version failed" . to_string ()) ;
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

        pub fn limit_direction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAttacksLayer3TopAttacksLimitDirection>,
        {
            self . limit_direction = value . try_into () . map_err (| _ | "conversion to `RadarGetAttacksLayer3TopAttacksLimitDirection` for limit_direction failed" . to_string ()) ;
            self
        }

        pub fn limit_per_location<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::num::NonZeroU64>,
        {
            self.limit_per_location = value.try_into().map_err(|_| {
                "conversion to `:: std :: num :: NonZeroU64` for limit_per_location failed"
                    .to_string()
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

        pub fn magnitude<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAttacksLayer3TopAttacksMagnitude>,
        {
            self.magnitude = value.try_into().map_err(|_| {
                "conversion to `RadarGetAttacksLayer3TopAttacksMagnitude` for magnitude failed"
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
            V: std::convert::TryInto<types::RadarGetAttacksLayer3TopAttacksNormalization>,
        {
            self . normalization = value . try_into () . map_err (| _ | "conversion to `RadarGetAttacksLayer3TopAttacksNormalization` for normalization failed" . to_string ()) ;
            self
        }

        pub fn protocol<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetAttacksLayer3TopAttacksProtocolItem>,
            >,
        {
            self . protocol = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer3TopAttacksProtocolItem >` for protocol failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/attacks/layer3/top/attacks`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                continent,
                date_end,
                date_range,
                date_start,
                format,
                ip_version,
                limit,
                limit_direction,
                limit_per_location,
                location,
                magnitude,
                name,
                normalization,
                protocol,
            } = self;
            let continent = continent.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let ip_version = ip_version.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let limit_direction = limit_direction.map_err(Error::InvalidRequest)?;
            let limit_per_location = limit_per_location.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let magnitude = magnitude.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let normalization = normalization.map_err(Error::InvalidRequest)?;
            let protocol = protocol.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/attacks/layer3/top/attacks", client.baseurl,);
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
                    "ipVersion",
                    &ip_version,
                ))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new(
                    "limitDirection",
                    &limit_direction,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "limitPerLocation",
                    &limit_per_location,
                ))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("magnitude", &magnitude))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new(
                    "normalization",
                    &normalization,
                ))
                .query(&progenitor_client::QueryParam::new("protocol", &protocol))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_attacks_layer3_top_attacks",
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
