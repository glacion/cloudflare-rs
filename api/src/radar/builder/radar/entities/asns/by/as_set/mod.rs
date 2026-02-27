use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_asns_as_set`]
    ///
    ///[`Client::radar_get_asns_as_set`]: crate::Client::radar_get_asns_as_set
    #[derive(Debug, Clone)]
    pub struct RadarGetAsnsAsSet<'a> {
        client: &'a crate::Client,
        asn: Result<i64, String>,
        format: Result<types::RadarGetAsnsAsSetFormat, String>,
    }
    impl<'a> RadarGetAsnsAsSet<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                asn: Err("asn was not initialized".to_string()),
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

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetAsnsAsSetFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetAsnsAsSetFormat` for format failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/entities/asns/{asn}/as_set`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                asn,
                format,
            } = self;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/entities/asns/{}/as_set",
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
                .query(&progenitor_client::QueryParam::new("format", &format))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_asns_as_set",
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
