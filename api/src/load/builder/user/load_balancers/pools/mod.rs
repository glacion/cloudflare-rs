use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::load_balancer_pools_list_pools`]
    ///
    ///[`Client::load_balancer_pools_list_pools`]: crate::Client::load_balancer_pools_list_pools
    #[derive(Debug, Clone)]
    pub struct LoadBalancerPoolsListPools<'a> {
        client: &'a crate::Client,
        monitor: Result<::std::string::String, String>,
    }
    impl<'a> LoadBalancerPoolsListPools<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                monitor: Err("monitor was not initialized".to_string()),
            }
        }

        pub fn monitor<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.monitor = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for monitor failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/user/load_balancers/pools`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, monitor } = self;
            let monitor = monitor.map_err(Error::InvalidRequest)?;
            let url = format!("{}/user/load_balancers/pools", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("monitor", &monitor))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "load_balancer_pools_list_pools",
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

    ///Builder for [`Client::load_balancer_pools_create_pool`]
    ///
    ///[`Client::load_balancer_pools_create_pool`]: crate::Client::load_balancer_pools_create_pool
    #[derive(Debug, Clone)]
    pub struct LoadBalancerPoolsCreatePool<'a> {
        client: &'a crate::Client,
        body: Result<types::builder::LoadBalancerPoolsCreatePoolBody, String>,
    }
    impl<'a> LoadBalancerPoolsCreatePool<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancerPoolsCreatePoolBody>,
            <V as std::convert::TryInto<types::LoadBalancerPoolsCreatePoolBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `LoadBalancerPoolsCreatePoolBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::LoadBalancerPoolsCreatePoolBody,
            ) -> types::builder::LoadBalancerPoolsCreatePoolBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/user/load_balancers/pools`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, body } = self;
            let body = body
                .and_then(|v| {
                    types::LoadBalancerPoolsCreatePoolBody::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/user/load_balancers/pools", client.baseurl,);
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
                operation_id: "load_balancer_pools_create_pool",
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

    ///Builder for [`Client::load_balancer_pools_patch_pools`]
    ///
    ///[`Client::load_balancer_pools_patch_pools`]: crate::Client::load_balancer_pools_patch_pools
    #[derive(Debug, Clone)]
    pub struct LoadBalancerPoolsPatchPools<'a> {
        client: &'a crate::Client,
        body: Result<::std::string::String, String>,
    }
    impl<'a> LoadBalancerPoolsPatchPools<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.body = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for body failed".to_string()
            });
            self
        }

        ///Sends a `PATCH` request to `/user/load_balancers/pools`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, body } = self;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!("{}/user/load_balancers/pools", client.baseurl,);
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
                operation_id: "load_balancer_pools_patch_pools",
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

mod by;

pub use by::*;
