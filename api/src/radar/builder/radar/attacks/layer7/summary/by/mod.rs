use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_attacks_layer7_summary`]
    ///
    ///[`Client::radar_get_attacks_layer7_summary`]: crate::Client::radar_get_attacks_layer7_summary
    #[derive(Debug, Clone)]
    pub struct RadarGetAttacksLayer7Summary<'a> {
        client: &'a crate::Client,
        dimension: Result<types::RadarGetAttacksLayer7SummaryDimension, String>,
        asn: Result<::std::vec::Vec<::std::string::String>, String>,
        continent: Result<::std::vec::Vec<::std::string::String>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range:
            Result<::std::vec::Vec<types::RadarGetAttacksLayer7SummaryDateRangeItem>, String>,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        format: Result<types::RadarGetAttacksLayer7SummaryFormat, String>,
        http_method:
            Result<::std::vec::Vec<types::RadarGetAttacksLayer7SummaryHttpMethodItem>, String>,
        http_version:
            Result<::std::vec::Vec<types::RadarGetAttacksLayer7SummaryHttpVersionItem>, String>,
        ip_version:
            Result<::std::vec::Vec<types::RadarGetAttacksLayer7SummaryIpVersionItem>, String>,
        limit_per_group: Result<i64, String>,
        location: Result<::std::vec::Vec<::std::string::String>, String>,
        mitigation_product: Result<
            ::std::vec::Vec<types::RadarGetAttacksLayer7SummaryMitigationProductItem>,
            String,
        >,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
    }
    impl<'a> RadarGetAttacksLayer7Summary<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                dimension: Err("dimension was not initialized".to_string()),
                asn: Err("asn was not initialized".to_string()),
                continent: Err("continent was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                http_method: Err("http_method was not initialized".to_string()),
                http_version: Err("http_version was not initialized".to_string()),
                ip_version: Err("ip_version was not initialized".to_string()),
                limit_per_group: Err("limit_per_group was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                mitigation_product: Err("mitigation_product was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
            }
        }

        pub fn dimension<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAttacksLayer7SummaryDimension>,
        {
            self.dimension = value.try_into().map_err(|_| {
                "conversion to `RadarGetAttacksLayer7SummaryDimension` for dimension failed"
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
                ::std::vec::Vec<types::RadarGetAttacksLayer7SummaryDateRangeItem>,
            >,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer7SummaryDateRangeItem >` for date_range failed" . to_string ()) ;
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
            V: std::convert::TryInto<types::RadarGetAttacksLayer7SummaryFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetAttacksLayer7SummaryFormat` for format failed".to_string()
            });
            self
        }

        pub fn http_method<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetAttacksLayer7SummaryHttpMethodItem>,
            >,
        {
            self . http_method = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer7SummaryHttpMethodItem >` for http_method failed" . to_string ()) ;
            self
        }

        pub fn http_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetAttacksLayer7SummaryHttpVersionItem>,
            >,
        {
            self . http_version = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer7SummaryHttpVersionItem >` for http_version failed" . to_string ()) ;
            self
        }

        pub fn ip_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetAttacksLayer7SummaryIpVersionItem>,
            >,
        {
            self . ip_version = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer7SummaryIpVersionItem >` for ip_version failed" . to_string ()) ;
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

        pub fn mitigation_product<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetAttacksLayer7SummaryMitigationProductItem>,
            >,
        {
            self . mitigation_product = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetAttacksLayer7SummaryMitigationProductItem >` for mitigation_product failed" . to_string ()) ;
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for name failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/attacks/layer7/summary/{dimension}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                dimension,
                asn,
                continent,
                date_end,
                date_range,
                date_start,
                format,
                http_method,
                http_version,
                ip_version,
                limit_per_group,
                location,
                mitigation_product,
                name,
            } = self;
            let dimension = dimension.map_err(Error::InvalidRequest)?;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let continent = continent.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let http_method = http_method.map_err(Error::InvalidRequest)?;
            let http_version = http_version.map_err(Error::InvalidRequest)?;
            let ip_version = ip_version.map_err(Error::InvalidRequest)?;
            let limit_per_group = limit_per_group.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let mitigation_product = mitigation_product.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/attacks/layer7/summary/{}",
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
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new(
                    "httpMethod",
                    &http_method,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "httpVersion",
                    &http_version,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "ipVersion",
                    &ip_version,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "limitPerGroup",
                    &limit_per_group,
                ))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new(
                    "mitigationProduct",
                    &mitigation_product,
                ))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_attacks_layer7_summary",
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
