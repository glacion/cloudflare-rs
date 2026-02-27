use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_asns_rel`]
    ///
    ///[`Client::radar_get_asns_rel`]: crate::Client::radar_get_asns_rel
    #[derive(Debug, Clone)]
    pub struct RadarGetAsnsRel<'a> {
        client: &'a crate::Client,
        asn: Result<i64, String>,
        asn2: Result<i64, String>,
        format: Result<types::RadarGetAsnsRelFormat, String>,
    }
    impl<'a> RadarGetAsnsRel<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                asn: Err("asn was not initialized".to_string()),
                asn2: Err("asn2 was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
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

        pub fn asn2<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.asn2 = value
                .try_into()
                .map_err(|_| "conversion to `i64` for asn2 failed".to_string());
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAsnsRelFormat>,
        {
            self.format = value
                .try_into()
                .map_err(|_| "conversion to `RadarGetAsnsRelFormat` for format failed".to_string());
            self
        }

        ///Sends a `GET` request to `/radar/entities/asns/{asn}/rel`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                asn,
                asn2,
                format,
            } = self;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let asn2 = asn2.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/entities/asns/{}/rel",
                client.baseurl,
                encode_path(&asn.to_string()),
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
                .query(&progenitor_client::QueryParam::new("asn2", &asn2))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_asns_rel",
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
