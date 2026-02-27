use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_email_security_summary_by_malicious`]
    ///
    ///[`Client::radar_get_email_security_summary_by_malicious`]: crate::Client::radar_get_email_security_summary_by_malicious
    #[derive(Debug, Clone)]
    pub struct RadarGetEmailSecuritySummaryByMalicious<'a> {
        client: &'a crate::Client,
        arc: Result<::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousArcItem>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<
            ::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousDateRangeItem>,
            String,
        >,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        dkim:
            Result<::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousDkimItem>, String>,
        dmarc: Result<
            ::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousDmarcItem>,
            String,
        >,
        format: Result<types::RadarGetEmailSecuritySummaryByMaliciousFormat, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        spf: Result<::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousSpfItem>, String>,
        tls_version: Result<
            ::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousTlsVersionItem>,
            String,
        >,
    }
    impl<'a> RadarGetEmailSecuritySummaryByMalicious<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                arc: Err("arc was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                dkim: Err("dkim was not initialized".to_string()),
                dmarc: Err("dmarc was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                spf: Err("spf was not initialized".to_string()),
                tls_version: Err("tls_version was not initialized".to_string()),
            }
        }

        pub fn arc<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousArcItem>,
            >,
        {
            self . arc = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecuritySummaryByMaliciousArcItem >` for arc failed" . to_string ()) ;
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
                ::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousDateRangeItem>,
            >,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecuritySummaryByMaliciousDateRangeItem >` for date_range failed" . to_string ()) ;
            self
        }

        pub fn date_start<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>>,
        {
            self . date_start = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: chrono :: DateTime < :: chrono :: offset :: Utc > >` for date_start failed" . to_string ()) ;
            self
        }

        pub fn dkim<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousDkimItem>,
            >,
        {
            self . dkim = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecuritySummaryByMaliciousDkimItem >` for dkim failed" . to_string ()) ;
            self
        }

        pub fn dmarc<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousDmarcItem>,
            >,
        {
            self . dmarc = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecuritySummaryByMaliciousDmarcItem >` for dmarc failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEmailSecuritySummaryByMaliciousFormat>,
        {
            self . format = value . try_into () . map_err (| _ | "conversion to `RadarGetEmailSecuritySummaryByMaliciousFormat` for format failed" . to_string ()) ;
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for name failed" . to_string ()) ;
            self
        }

        pub fn spf<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousSpfItem>,
            >,
        {
            self . spf = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecuritySummaryByMaliciousSpfItem >` for spf failed" . to_string ()) ;
            self
        }

        pub fn tls_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailSecuritySummaryByMaliciousTlsVersionItem>,
            >,
        {
            self . tls_version = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecuritySummaryByMaliciousTlsVersionItem >` for tls_version failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/email/security/summary/malicious`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                arc,
                date_end,
                date_range,
                date_start,
                dkim,
                dmarc,
                format,
                name,
                spf,
                tls_version,
            } = self;
            let arc = arc.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let dkim = dkim.map_err(Error::InvalidRequest)?;
            let dmarc = dmarc.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let spf = spf.map_err(Error::InvalidRequest)?;
            let tls_version = tls_version.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/email/security/summary/malicious", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("arc", &arc))
                .query(&progenitor_client::QueryParam::new("dateEnd", &date_end))
                .query(&progenitor_client::QueryParam::new(
                    "dateRange",
                    &date_range,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "dateStart",
                    &date_start,
                ))
                .query(&progenitor_client::QueryParam::new("dkim", &dkim))
                .query(&progenitor_client::QueryParam::new("dmarc", &dmarc))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new("spf", &spf))
                .query(&progenitor_client::QueryParam::new(
                    "tlsVersion",
                    &tls_version,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_email_security_summary_by_malicious",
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
