use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::load_balancer_pools_pool_details`]
    ///
    ///[`Client::load_balancer_pools_pool_details`]: crate::Client::load_balancer_pools_pool_details
    #[derive(Debug, Clone)]
    pub struct LoadBalancerPoolsPoolDetails<'a> {
        client: &'a crate::Client,
        pool_id: Result<types::LoadBalancingSchemasIdentifier, String>,
    }
    impl<'a> LoadBalancerPoolsPoolDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                pool_id: Err("pool_id was not initialized".to_string()),
            }
        }

        pub fn pool_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancingSchemasIdentifier>,
        {
            self.pool_id = value.try_into().map_err(|_| {
                "conversion to `LoadBalancingSchemasIdentifier` for pool_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/user/load_balancers/pools/{pool_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, pool_id } = self;
            let pool_id = pool_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/load_balancers/pools/{}",
                client.baseurl,
                encode_path(&pool_id.to_string()),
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
                operation_id: "load_balancer_pools_pool_details",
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

    ///Builder for [`Client::load_balancer_pools_update_pool`]
    ///
    ///[`Client::load_balancer_pools_update_pool`]: crate::Client::load_balancer_pools_update_pool
    #[derive(Debug, Clone)]
    pub struct LoadBalancerPoolsUpdatePool<'a> {
        client: &'a crate::Client,
        pool_id: Result<types::LoadBalancingSchemasIdentifier, String>,
        body: Result<types::builder::LoadBalancerPoolsUpdatePoolBody, String>,
    }
    impl<'a> LoadBalancerPoolsUpdatePool<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                pool_id: Err("pool_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn pool_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancingSchemasIdentifier>,
        {
            self.pool_id = value.try_into().map_err(|_| {
                "conversion to `LoadBalancingSchemasIdentifier` for pool_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancerPoolsUpdatePoolBody>,
            <V as std::convert::TryInto<types::LoadBalancerPoolsUpdatePoolBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `LoadBalancerPoolsUpdatePoolBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::LoadBalancerPoolsUpdatePoolBody,
            ) -> types::builder::LoadBalancerPoolsUpdatePoolBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/user/load_balancers/pools/{pool_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                pool_id,
                body,
            } = self;
            let pool_id = pool_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::LoadBalancerPoolsUpdatePoolBody::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/load_balancers/pools/{}",
                client.baseurl,
                encode_path(&pool_id.to_string()),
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
                operation_id: "load_balancer_pools_update_pool",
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

    ///Builder for [`Client::load_balancer_pools_delete_pool`]
    ///
    ///[`Client::load_balancer_pools_delete_pool`]: crate::Client::load_balancer_pools_delete_pool
    #[derive(Debug, Clone)]
    pub struct LoadBalancerPoolsDeletePool<'a> {
        client: &'a crate::Client,
        pool_id: Result<types::LoadBalancingSchemasIdentifier, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> LoadBalancerPoolsDeletePool<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                pool_id: Err("pool_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn pool_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancingSchemasIdentifier>,
        {
            self.pool_id = value.try_into().map_err(|_| {
                "conversion to `LoadBalancingSchemasIdentifier` for pool_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: serde_json :: Map < :: std :: string :: String , :: serde_json :: Value >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `DELETE` request to `/user/load_balancers/pools/{pool_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                pool_id,
                body,
            } = self;
            let pool_id = pool_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/load_balancers/pools/{}",
                client.baseurl,
                encode_path(&pool_id.to_string()),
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
                operation_id: "load_balancer_pools_delete_pool",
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

    ///Builder for [`Client::load_balancer_pools_patch_pool`]
    ///
    ///[`Client::load_balancer_pools_patch_pool`]: crate::Client::load_balancer_pools_patch_pool
    #[derive(Debug, Clone)]
    pub struct LoadBalancerPoolsPatchPool<'a> {
        client: &'a crate::Client,
        pool_id: Result<types::LoadBalancingSchemasIdentifier, String>,
        body: Result<types::builder::LoadBalancerPoolsPatchPoolBody, String>,
    }
    impl<'a> LoadBalancerPoolsPatchPool<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                pool_id: Err("pool_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn pool_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancingSchemasIdentifier>,
        {
            self.pool_id = value.try_into().map_err(|_| {
                "conversion to `LoadBalancingSchemasIdentifier` for pool_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancerPoolsPatchPoolBody>,
            <V as std::convert::TryInto<types::LoadBalancerPoolsPatchPoolBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `LoadBalancerPoolsPatchPoolBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::LoadBalancerPoolsPatchPoolBody,
            ) -> types::builder::LoadBalancerPoolsPatchPoolBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to `/user/load_balancers/pools/{pool_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                pool_id,
                body,
            } = self;
            let pool_id = pool_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::LoadBalancerPoolsPatchPoolBody::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/load_balancers/pools/{}",
                client.baseurl,
                encode_path(&pool_id.to_string()),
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
                operation_id: "load_balancer_pools_patch_pool",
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
