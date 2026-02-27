use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::diagnostics_endpoint_healthcheck_list`]
    ///
    ///[`Client::diagnostics_endpoint_healthcheck_list`]: crate::Client::diagnostics_endpoint_healthcheck_list
    #[derive(Debug, Clone)]
    pub struct DiagnosticsEndpointHealthcheckList<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicTransitIdentifier, String>,
    }
    impl<'a> DiagnosticsEndpointHealthcheckList<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `MagicTransitIdentifier` for account_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/accounts/{account_id}/diagnostics/endpoint-healthchecks`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, account_id } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/diagnostics/endpoint-healthchecks",
                client.baseurl,
                encode_path(&account_id.to_string()),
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
                operation_id: "diagnostics_endpoint_healthcheck_list",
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

    ///Builder for [`Client::diagnostics_endpoint_healthcheck_create`]
    ///
    ///[`Client::diagnostics_endpoint_healthcheck_create`]: crate::Client::diagnostics_endpoint_healthcheck_create
    #[derive(Debug, Clone)]
    pub struct DiagnosticsEndpointHealthcheckCreate<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicTransitIdentifier, String>,
        body: Result<types::builder::MagicTransitEndpointHealthCheck, String>,
    }
    impl<'a> DiagnosticsEndpointHealthcheckCreate<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `MagicTransitIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitEndpointHealthCheck>,
            <V as std::convert::TryInto<types::MagicTransitEndpointHealthCheck>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `MagicTransitEndpointHealthCheck` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::MagicTransitEndpointHealthCheck,
            ) -> types::builder::MagicTransitEndpointHealthCheck,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to
        /// `/accounts/{account_id}/diagnostics/endpoint-healthchecks`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::MagicTransitEndpointHealthCheck::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/diagnostics/endpoint-healthchecks",
                client.baseurl,
                encode_path(&account_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "diagnostics_endpoint_healthcheck_create",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                201u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }

    ///Builder for [`Client::diagnostics_endpoint_healthcheck_get`]
    ///
    ///[`Client::diagnostics_endpoint_healthcheck_get`]: crate::Client::diagnostics_endpoint_healthcheck_get
    #[derive(Debug, Clone)]
    pub struct DiagnosticsEndpointHealthcheckGet<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicTransitIdentifier, String>,
        id: Result<types::MagicTransitUuid, String>,
    }
    impl<'a> DiagnosticsEndpointHealthcheckGet<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                id: Err("id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `MagicTransitIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitUuid>,
        {
            self.id = value
                .try_into()
                .map_err(|_| "conversion to `MagicTransitUuid` for id failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/accounts/{account_id}/diagnostics/endpoint-healthchecks/{id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let id = id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/diagnostics/endpoint-healthchecks/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&id.to_string()),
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
                operation_id: "diagnostics_endpoint_healthcheck_get",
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

    ///Builder for [`Client::diagnostics_endpoint_healthcheck_update`]
    ///
    ///[`Client::diagnostics_endpoint_healthcheck_update`]: crate::Client::diagnostics_endpoint_healthcheck_update
    #[derive(Debug, Clone)]
    pub struct DiagnosticsEndpointHealthcheckUpdate<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicTransitIdentifier, String>,
        id: Result<types::MagicTransitUuid, String>,
        body: Result<types::builder::MagicTransitEndpointHealthCheck, String>,
    }
    impl<'a> DiagnosticsEndpointHealthcheckUpdate<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                id: Err("id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `MagicTransitIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitUuid>,
        {
            self.id = value
                .try_into()
                .map_err(|_| "conversion to `MagicTransitUuid` for id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitEndpointHealthCheck>,
            <V as std::convert::TryInto<types::MagicTransitEndpointHealthCheck>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `MagicTransitEndpointHealthCheck` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::MagicTransitEndpointHealthCheck,
            ) -> types::builder::MagicTransitEndpointHealthCheck,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to
        /// `/accounts/{account_id}/diagnostics/endpoint-healthchecks/{id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let id = id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::MagicTransitEndpointHealthCheck::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/diagnostics/endpoint-healthchecks/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .put(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "diagnostics_endpoint_healthcheck_update",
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

    ///Builder for [`Client::diagnostics_endpoint_healthcheck_delete`]
    ///
    ///[`Client::diagnostics_endpoint_healthcheck_delete`]: crate::Client::diagnostics_endpoint_healthcheck_delete
    #[derive(Debug, Clone)]
    pub struct DiagnosticsEndpointHealthcheckDelete<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicTransitIdentifier, String>,
        id: Result<types::MagicTransitUuid, String>,
    }
    impl<'a> DiagnosticsEndpointHealthcheckDelete<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                id: Err("id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `MagicTransitIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitUuid>,
        {
            self.id = value
                .try_into()
                .map_err(|_| "conversion to `MagicTransitUuid` for id failed".to_string());
            self
        }

        ///Sends a `DELETE` request to
        /// `/accounts/{account_id}/diagnostics/endpoint-healthchecks/{id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let id = id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/diagnostics/endpoint-healthchecks/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&id.to_string()),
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
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "diagnostics_endpoint_healthcheck_delete",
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

    ///Builder for [`Client::diagnostics_traceroute`]
    ///
    ///[`Client::diagnostics_traceroute`]: crate::Client::diagnostics_traceroute
    #[derive(Debug, Clone)]
    pub struct DiagnosticsTraceroute<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicTransitIdentifier, String>,
        body: Result<types::builder::DiagnosticsTracerouteBody, String>,
    }
    impl<'a> DiagnosticsTraceroute<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicTransitIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `MagicTransitIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DiagnosticsTracerouteBody>,
            <V as std::convert::TryInto<types::DiagnosticsTracerouteBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `DiagnosticsTracerouteBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::DiagnosticsTracerouteBody,
            ) -> types::builder::DiagnosticsTracerouteBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to
        /// `/accounts/{account_id}/diagnostics/traceroute`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::DiagnosticsTracerouteBody::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/diagnostics/traceroute",
                client.baseurl,
                encode_path(&account_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "diagnostics_traceroute",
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
