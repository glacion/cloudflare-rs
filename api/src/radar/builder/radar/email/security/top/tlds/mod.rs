use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_email_security_top_tlds_by_messages`]
    ///
    ///[`Client::radar_get_email_security_top_tlds_by_messages`]: crate::Client::radar_get_email_security_top_tlds_by_messages
    #[derive(Debug, Clone)]
    pub struct RadarGetEmailSecurityTopTldsByMessages<'a> {
        client: &'a crate::Client,
        arc: Result<::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesArcItem>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<
            ::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesDateRangeItem>,
            String,
        >,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        dkim:
            Result<::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesDkimItem>, String>,
        dmarc:
            Result<::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesDmarcItem>, String>,
        format: Result<types::RadarGetEmailSecurityTopTldsByMessagesFormat, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        spf: Result<::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesSpfItem>, String>,
        tld_category: Result<types::RadarGetEmailSecurityTopTldsByMessagesTldCategory, String>,
        tls_version: Result<
            ::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesTlsVersionItem>,
            String,
        >,
    }
    impl<'a> RadarGetEmailSecurityTopTldsByMessages<'a> {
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
                limit: Err("limit was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                spf: Err("spf was not initialized".to_string()),
                tld_category: Err("tld_category was not initialized".to_string()),
                tls_version: Err("tls_version was not initialized".to_string()),
            }
        }

        pub fn arc<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesArcItem>,
            >,
        {
            self . arc = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecurityTopTldsByMessagesArcItem >` for arc failed" . to_string ()) ;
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
                ::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesDateRangeItem>,
            >,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecurityTopTldsByMessagesDateRangeItem >` for date_range failed" . to_string ()) ;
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
                ::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesDkimItem>,
            >,
        {
            self . dkim = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecurityTopTldsByMessagesDkimItem >` for dkim failed" . to_string ()) ;
            self
        }

        pub fn dmarc<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesDmarcItem>,
            >,
        {
            self . dmarc = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecurityTopTldsByMessagesDmarcItem >` for dmarc failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEmailSecurityTopTldsByMessagesFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetEmailSecurityTopTldsByMessagesFormat` for format failed"
                    .to_string()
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
                ::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesSpfItem>,
            >,
        {
            self . spf = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecurityTopTldsByMessagesSpfItem >` for spf failed" . to_string ()) ;
            self
        }

        pub fn tld_category<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEmailSecurityTopTldsByMessagesTldCategory>,
        {
            self . tld_category = value . try_into () . map_err (| _ | "conversion to `RadarGetEmailSecurityTopTldsByMessagesTldCategory` for tld_category failed" . to_string ()) ;
            self
        }

        pub fn tls_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailSecurityTopTldsByMessagesTlsVersionItem>,
            >,
        {
            self . tls_version = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailSecurityTopTldsByMessagesTlsVersionItem >` for tls_version failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/email/security/top/tlds`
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
                limit,
                name,
                spf,
                tld_category,
                tls_version,
            } = self;
            let arc = arc.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let dkim = dkim.map_err(Error::InvalidRequest)?;
            let dmarc = dmarc.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let spf = spf.map_err(Error::InvalidRequest)?;
            let tld_category = tld_category.map_err(Error::InvalidRequest)?;
            let tls_version = tls_version.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/email/security/top/tlds", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new("spf", &spf))
                .query(&progenitor_client::QueryParam::new(
                    "tldCategory",
                    &tld_category,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "tlsVersion",
                    &tls_version,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_email_security_top_tlds_by_messages",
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
