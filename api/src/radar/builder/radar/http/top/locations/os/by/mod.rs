use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_http_top_locations_by_operating_system`]
    ///
    ///[`Client::radar_get_http_top_locations_by_operating_system`]: crate::Client::radar_get_http_top_locations_by_operating_system
    #[derive(Debug, Clone)]
    pub struct RadarGetHttpTopLocationsByOperatingSystem<'a> {
        client: &'a crate::Client,
        os: Result<types::RadarGetHttpTopLocationsByOperatingSystemOs, String>,
        asn: Result<::std::vec::Vec<::std::string::String>, String>,
        bot_class: Result<
            ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemBotClassItem>,
            String,
        >,
        browser_family: Result<
            ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemBrowserFamilyItem>,
            String,
        >,
        continent: Result<::std::vec::Vec<::std::string::String>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<
            ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemDateRangeItem>,
            String,
        >,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        device_type: Result<
            ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemDeviceTypeItem>,
            String,
        >,
        format: Result<types::RadarGetHttpTopLocationsByOperatingSystemFormat, String>,
        geo_id: Result<::std::vec::Vec<::std::string::String>, String>,
        http_protocol: Result<
            ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemHttpProtocolItem>,
            String,
        >,
        http_version: Result<
            ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemHttpVersionItem>,
            String,
        >,
        ip_version: Result<
            ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemIpVersionItem>,
            String,
        >,
        limit: Result<::std::num::NonZeroU64, String>,
        location: Result<::std::vec::Vec<::std::string::String>, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        tls_version: Result<
            ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemTlsVersionItem>,
            String,
        >,
    }
    impl<'a> RadarGetHttpTopLocationsByOperatingSystem<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                os: Err("os was not initialized".to_string()),
                asn: Err("asn was not initialized".to_string()),
                bot_class: Err("bot_class was not initialized".to_string()),
                browser_family: Err("browser_family was not initialized".to_string()),
                continent: Err("continent was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                device_type: Err("device_type was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                geo_id: Err("geo_id was not initialized".to_string()),
                http_protocol: Err("http_protocol was not initialized".to_string()),
                http_version: Err("http_version was not initialized".to_string()),
                ip_version: Err("ip_version was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                tls_version: Err("tls_version was not initialized".to_string()),
            }
        }

        pub fn os<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetHttpTopLocationsByOperatingSystemOs>,
        {
            self.os = value.try_into().map_err(|_| {
                "conversion to `RadarGetHttpTopLocationsByOperatingSystemOs` for os failed"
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

        pub fn bot_class<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemBotClassItem>,
            >,
        {
            self . bot_class = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetHttpTopLocationsByOperatingSystemBotClassItem >` for bot_class failed" . to_string ()) ;
            self
        }

        pub fn browser_family<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemBrowserFamilyItem>,
            >,
        {
            self . browser_family = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetHttpTopLocationsByOperatingSystemBrowserFamilyItem >` for browser_family failed" . to_string ()) ;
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
                ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemDateRangeItem>,
            >,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetHttpTopLocationsByOperatingSystemDateRangeItem >` for date_range failed" . to_string ()) ;
            self
        }

        pub fn date_start<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>>,
        {
            self . date_start = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: chrono :: DateTime < :: chrono :: offset :: Utc > >` for date_start failed" . to_string ()) ;
            self
        }

        pub fn device_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemDeviceTypeItem>,
            >,
        {
            self . device_type = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetHttpTopLocationsByOperatingSystemDeviceTypeItem >` for device_type failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetHttpTopLocationsByOperatingSystemFormat>,
        {
            self . format = value . try_into () . map_err (| _ | "conversion to `RadarGetHttpTopLocationsByOperatingSystemFormat` for format failed" . to_string ()) ;
            self
        }

        pub fn geo_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . geo_id = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for geo_id failed" . to_string ()) ;
            self
        }

        pub fn http_protocol<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemHttpProtocolItem>,
            >,
        {
            self . http_protocol = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetHttpTopLocationsByOperatingSystemHttpProtocolItem >` for http_protocol failed" . to_string ()) ;
            self
        }

        pub fn http_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemHttpVersionItem>,
            >,
        {
            self . http_version = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetHttpTopLocationsByOperatingSystemHttpVersionItem >` for http_version failed" . to_string ()) ;
            self
        }

        pub fn ip_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemIpVersionItem>,
            >,
        {
            self . ip_version = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetHttpTopLocationsByOperatingSystemIpVersionItem >` for ip_version failed" . to_string ()) ;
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

        pub fn tls_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetHttpTopLocationsByOperatingSystemTlsVersionItem>,
            >,
        {
            self . tls_version = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetHttpTopLocationsByOperatingSystemTlsVersionItem >` for tls_version failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/http/top/locations/os/{os}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                os,
                asn,
                bot_class,
                browser_family,
                continent,
                date_end,
                date_range,
                date_start,
                device_type,
                format,
                geo_id,
                http_protocol,
                http_version,
                ip_version,
                limit,
                location,
                name,
                tls_version,
            } = self;
            let os = os.map_err(Error::InvalidRequest)?;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let bot_class = bot_class.map_err(Error::InvalidRequest)?;
            let browser_family = browser_family.map_err(Error::InvalidRequest)?;
            let continent = continent.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let device_type = device_type.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let geo_id = geo_id.map_err(Error::InvalidRequest)?;
            let http_protocol = http_protocol.map_err(Error::InvalidRequest)?;
            let http_version = http_version.map_err(Error::InvalidRequest)?;
            let ip_version = ip_version.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let tls_version = tls_version.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/http/top/locations/os/{}",
                client.baseurl,
                encode_path(&os.to_string()),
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
                .query(&progenitor_client::QueryParam::new("botClass", &bot_class))
                .query(&progenitor_client::QueryParam::new(
                    "browserFamily",
                    &browser_family,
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
                .query(&progenitor_client::QueryParam::new(
                    "deviceType",
                    &device_type,
                ))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("geoId", &geo_id))
                .query(&progenitor_client::QueryParam::new(
                    "httpProtocol",
                    &http_protocol,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "httpVersion",
                    &http_version,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "ipVersion",
                    &ip_version,
                ))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new(
                    "tlsVersion",
                    &tls_version,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_http_top_locations_by_operating_system",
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
