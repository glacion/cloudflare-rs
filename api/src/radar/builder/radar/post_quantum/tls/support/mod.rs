use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_post_quantum_tls_support`]
    ///
    ///[`Client::radar_get_post_quantum_tls_support`]: crate::Client::radar_get_post_quantum_tls_support
    #[derive(Debug, Clone)]
    pub struct RadarGetPostQuantumTlsSupport<'a> {
        client: &'a crate::Client,
        host: Result<types::RadarGetPostQuantumTlsSupportHost, String>,
    }
    impl<'a> RadarGetPostQuantumTlsSupport<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                host: Err("host was not initialized".to_string()),
            }
        }

        pub fn host<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetPostQuantumTlsSupportHost>,
        {
            self.host = value.try_into().map_err(|_| {
                "conversion to `RadarGetPostQuantumTlsSupportHost` for host failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/post_quantum/tls/support`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, host } = self;
            let host = host.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/post_quantum/tls/support", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("host", &host))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_post_quantum_tls_support",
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
