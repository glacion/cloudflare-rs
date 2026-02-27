use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::load_balancers_list_load_balancers`]
    ///
    ///[`Client::load_balancers_list_load_balancers`]: crate::Client::load_balancers_list_load_balancers
    #[derive(Debug, Clone)]
    pub struct LoadBalancersListLoadBalancers<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::LoadBalancingLoadBalancerComponentsSchemasIdentifier, String>,
    }
    impl<'a> LoadBalancersListLoadBalancers<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancingLoadBalancerComponentsSchemasIdentifier>,
        {
            self . zone_id = value . try_into () . map_err (| _ | "conversion to `LoadBalancingLoadBalancerComponentsSchemasIdentifier` for zone_id failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/load_balancers`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, zone_id } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/load_balancers",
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
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "load_balancers_list_load_balancers",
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

    ///Builder for [`Client::load_balancers_create_load_balancer`]
    ///
    ///[`Client::load_balancers_create_load_balancer`]: crate::Client::load_balancers_create_load_balancer
    #[derive(Debug, Clone)]
    pub struct LoadBalancersCreateLoadBalancer<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::LoadBalancingLoadBalancerComponentsSchemasIdentifier, String>,
        body: Result<types::builder::LoadBalancersCreateLoadBalancerBody, String>,
    }
    impl<'a> LoadBalancersCreateLoadBalancer<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancingLoadBalancerComponentsSchemasIdentifier>,
        {
            self . zone_id = value . try_into () . map_err (| _ | "conversion to `LoadBalancingLoadBalancerComponentsSchemasIdentifier` for zone_id failed" . to_string ()) ;
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancersCreateLoadBalancerBody>,
            <V as std::convert::TryInto<types::LoadBalancersCreateLoadBalancerBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `LoadBalancersCreateLoadBalancerBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::LoadBalancersCreateLoadBalancerBody,
            ) -> types::builder::LoadBalancersCreateLoadBalancerBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/zones/{zone_id}/load_balancers`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::LoadBalancersCreateLoadBalancerBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/load_balancers",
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
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "load_balancers_create_load_balancer",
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
