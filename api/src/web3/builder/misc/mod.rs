use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::web3_hostname_web3_hostname_details`]
    ///
    ///[`Client::web3_hostname_web3_hostname_details`]: crate::Client::web3_hostname_web3_hostname_details
    #[derive(Debug, Clone)]
    pub struct Web3HostnameWeb3HostnameDetails<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::Web3Identifier, String>,
        identifier: Result<types::Web3Identifier, String>,
    }
    impl<'a> Web3HostnameWeb3HostnameDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                identifier: Err("identifier was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::Web3Identifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `Web3Identifier` for zone_id failed".to_string());
            self
        }

        pub fn identifier<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::Web3Identifier>,
        {
            self.identifier = value
                .try_into()
                .map_err(|_| "conversion to `Web3Identifier` for identifier failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/web3/hostnames/{identifier}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                identifier,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let identifier = identifier.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/web3/hostnames/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&identifier.to_string()),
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
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "web3_hostname_web3_hostname_details",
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

    ///Builder for [`Client::web3_hostname_delete_web3_hostname`]
    ///
    ///[`Client::web3_hostname_delete_web3_hostname`]: crate::Client::web3_hostname_delete_web3_hostname
    #[derive(Debug, Clone)]
    pub struct Web3HostnameDeleteWeb3Hostname<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::Web3Identifier, String>,
        identifier: Result<types::Web3Identifier, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> Web3HostnameDeleteWeb3Hostname<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                identifier: Err("identifier was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::Web3Identifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `Web3Identifier` for zone_id failed".to_string());
            self
        }

        pub fn identifier<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::Web3Identifier>,
        {
            self.identifier = value
                .try_into()
                .map_err(|_| "conversion to `Web3Identifier` for identifier failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: serde_json :: Map < :: std :: string :: String , :: serde_json :: Value >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `DELETE` request to
        /// `/zones/{zone_id}/web3/hostnames/{identifier}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                identifier,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let identifier = identifier.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/web3/hostnames/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&identifier.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .delete(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "web3_hostname_delete_web3_hostname",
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

    ///Builder for [`Client::web3_hostname_edit_web3_hostname`]
    ///
    ///[`Client::web3_hostname_edit_web3_hostname`]: crate::Client::web3_hostname_edit_web3_hostname
    #[derive(Debug, Clone)]
    pub struct Web3HostnameEditWeb3Hostname<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::Web3Identifier, String>,
        identifier: Result<types::Web3Identifier, String>,
        body: Result<types::builder::Web3ModifyRequest, String>,
    }
    impl<'a> Web3HostnameEditWeb3Hostname<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                identifier: Err("identifier was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::Web3Identifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `Web3Identifier` for zone_id failed".to_string());
            self
        }

        pub fn identifier<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::Web3Identifier>,
        {
            self.identifier = value
                .try_into()
                .map_err(|_| "conversion to `Web3Identifier` for identifier failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::Web3ModifyRequest>,
            <V as std::convert::TryInto<types::Web3ModifyRequest>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `Web3ModifyRequest` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::Web3ModifyRequest,
            ) -> types::builder::Web3ModifyRequest,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to
        /// `/zones/{zone_id}/web3/hostnames/{identifier}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                identifier,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let identifier = identifier.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::Web3ModifyRequest::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/web3/hostnames/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&identifier.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .patch(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "web3_hostname_edit_web3_hostname",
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
