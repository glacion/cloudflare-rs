use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::ssl_verification_ssl_verification_details`]
    ///
    ///[`Client::ssl_verification_ssl_verification_details`]: crate::Client::ssl_verification_ssl_verification_details
    #[derive(Debug, Clone)]
    pub struct SslVerificationSslVerificationDetails<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::TlsCertificatesAndHostnamesIdentifier, String>,
        retry: Result<bool, String>,
    }
    impl<'a> SslVerificationSslVerificationDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                retry: Err("retry was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::TlsCertificatesAndHostnamesIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `TlsCertificatesAndHostnamesIdentifier` for zone_id failed"
                    .to_string()
            });
            self
        }

        pub fn retry<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.retry = value
                .try_into()
                .map_err(|_| "conversion to `bool` for retry failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/ssl/verification`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                retry,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let retry = retry.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/ssl/verification",
                client.baseurl,
                encode_path(&zone_id.to_string()),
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
                .query(&progenitor_client::QueryParam::new("retry", &retry))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "ssl_verification_ssl_verification_details",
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
