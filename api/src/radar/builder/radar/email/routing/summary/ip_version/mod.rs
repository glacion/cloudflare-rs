use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_email_routing_summary_by_ip_version`]
    ///
    ///[`Client::radar_get_email_routing_summary_by_ip_version`]: crate::Client::radar_get_email_routing_summary_by_ip_version
    #[derive(Debug, Clone)]
    pub struct RadarGetEmailRoutingSummaryByIpVersion<'a> {
        client: &'a crate::Client,
        arc: Result<::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionArcItem>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<
            ::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionDateRangeItem>,
            String,
        >,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        dkim:
            Result<::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionDkimItem>, String>,
        dmarc:
            Result<::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionDmarcItem>, String>,
        encrypted: Result<
            ::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionEncryptedItem>,
            String,
        >,
        format: Result<types::RadarGetEmailRoutingSummaryByIpVersionFormat, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        spf: Result<::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionSpfItem>, String>,
    }
    impl<'a> RadarGetEmailRoutingSummaryByIpVersion<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                arc: Err("arc was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                dkim: Err("dkim was not initialized".to_string()),
                dmarc: Err("dmarc was not initialized".to_string()),
                encrypted: Err("encrypted was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                spf: Err("spf was not initialized".to_string()),
            }
        }

        pub fn arc<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionArcItem>,
            >,
        {
            self . arc = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailRoutingSummaryByIpVersionArcItem >` for arc failed" . to_string ()) ;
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
                ::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionDateRangeItem>,
            >,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailRoutingSummaryByIpVersionDateRangeItem >` for date_range failed" . to_string ()) ;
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
                ::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionDkimItem>,
            >,
        {
            self . dkim = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailRoutingSummaryByIpVersionDkimItem >` for dkim failed" . to_string ()) ;
            self
        }

        pub fn dmarc<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionDmarcItem>,
            >,
        {
            self . dmarc = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailRoutingSummaryByIpVersionDmarcItem >` for dmarc failed" . to_string ()) ;
            self
        }

        pub fn encrypted<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionEncryptedItem>,
            >,
        {
            self . encrypted = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailRoutingSummaryByIpVersionEncryptedItem >` for encrypted failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEmailRoutingSummaryByIpVersionFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetEmailRoutingSummaryByIpVersionFormat` for format failed"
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

        pub fn spf<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetEmailRoutingSummaryByIpVersionSpfItem>,
            >,
        {
            self . spf = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetEmailRoutingSummaryByIpVersionSpfItem >` for spf failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/email/routing/summary/ip_version`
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
                encrypted,
                format,
                name,
                spf,
            } = self;
            let arc = arc.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let dkim = dkim.map_err(Error::InvalidRequest)?;
            let dmarc = dmarc.map_err(Error::InvalidRequest)?;
            let encrypted = encrypted.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let spf = spf.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/email/routing/summary/ip_version", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("encrypted", &encrypted))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new("spf", &spf))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_email_routing_summary_by_ip_version",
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
