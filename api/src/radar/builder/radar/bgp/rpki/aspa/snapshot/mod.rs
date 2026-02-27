use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_bgp_rpki_aspa_snapshot`]
    ///
    ///[`Client::radar_get_bgp_rpki_aspa_snapshot`]: crate::Client::radar_get_bgp_rpki_aspa_snapshot
    #[derive(Debug, Clone)]
    pub struct RadarGetBgpRpkiAspaSnapshot<'a> {
        client: &'a crate::Client,
        customer_asn: Result<i64, String>,
        date: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        format: Result<types::RadarGetBgpRpkiAspaSnapshotFormat, String>,
        include_asn_info: Result<bool, String>,
        provider_asn: Result<i64, String>,
    }
    impl<'a> RadarGetBgpRpkiAspaSnapshot<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                customer_asn: Err("customer_asn was not initialized".to_string()),
                date: Err("date was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                include_asn_info: Err("include_asn_info was not initialized".to_string()),
                provider_asn: Err("provider_asn was not initialized".to_string()),
            }
        }

        pub fn customer_asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.customer_asn = value
                .try_into()
                .map_err(|_| "conversion to `i64` for customer_asn failed".to_string());
            self
        }

        pub fn date<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
        {
            self . date = value . try_into () . map_err (| _ | "conversion to `:: chrono :: DateTime < :: chrono :: offset :: Utc >` for date failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBgpRpkiAspaSnapshotFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetBgpRpkiAspaSnapshotFormat` for format failed".to_string()
            });
            self
        }

        pub fn include_asn_info<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.include_asn_info = value
                .try_into()
                .map_err(|_| "conversion to `bool` for include_asn_info failed".to_string());
            self
        }

        pub fn provider_asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.provider_asn = value
                .try_into()
                .map_err(|_| "conversion to `i64` for provider_asn failed".to_string());
            self
        }

        ///Sends a `GET` request to `/radar/bgp/rpki/aspa/snapshot`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                customer_asn,
                date,
                format,
                include_asn_info,
                provider_asn,
            } = self;
            let customer_asn = customer_asn.map_err(Error::InvalidRequest)?;
            let date = date.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let include_asn_info = include_asn_info.map_err(Error::InvalidRequest)?;
            let provider_asn = provider_asn.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/bgp/rpki/aspa/snapshot", client.baseurl,);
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
                    "customerAsn",
                    &customer_asn,
                ))
                .query(&progenitor_client::QueryParam::new("date", &date))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new(
                    "includeAsnInfo",
                    &include_asn_info,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "providerAsn",
                    &provider_asn,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_bgp_rpki_aspa_snapshot",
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
