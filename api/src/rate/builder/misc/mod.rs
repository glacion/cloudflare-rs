use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::rate_limits_for_a_zone_get_a_rate_limit`]
    ///
    ///[`Client::rate_limits_for_a_zone_get_a_rate_limit`]: crate::Client::rate_limits_for_a_zone_get_a_rate_limit
    #[derive(Debug, Clone)]
    pub struct RateLimitsForAZoneGetARateLimit<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FirewallIdentifier, String>,
        rate_limit_id: Result<types::FirewallRateLimitId, String>,
    }
    impl<'a> RateLimitsForAZoneGetARateLimit<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                rate_limit_id: Err("rate_limit_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `FirewallIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn rate_limit_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallRateLimitId>,
        {
            self.rate_limit_id = value.try_into().map_err(|_| {
                "conversion to `FirewallRateLimitId` for rate_limit_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/rate_limits/{rate_limit_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                rate_limit_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let rate_limit_id = rate_limit_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/rate_limits/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&rate_limit_id.to_string()),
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
                operation_id: "rate_limits_for_a_zone_get_a_rate_limit",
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

    ///Builder for [`Client::rate_limits_for_a_zone_update_a_rate_limit`]
    ///
    ///[`Client::rate_limits_for_a_zone_update_a_rate_limit`]: crate::Client::rate_limits_for_a_zone_update_a_rate_limit
    #[derive(Debug, Clone)]
    pub struct RateLimitsForAZoneUpdateARateLimit<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FirewallIdentifier, String>,
        rate_limit_id: Result<types::FirewallRateLimitId, String>,
        body: Result<types::builder::RateLimitsForAZoneUpdateARateLimitBody, String>,
    }
    impl<'a> RateLimitsForAZoneUpdateARateLimit<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                rate_limit_id: Err("rate_limit_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `FirewallIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn rate_limit_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallRateLimitId>,
        {
            self.rate_limit_id = value.try_into().map_err(|_| {
                "conversion to `FirewallRateLimitId` for rate_limit_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RateLimitsForAZoneUpdateARateLimitBody>,
            <V as std::convert::TryInto<types::RateLimitsForAZoneUpdateARateLimitBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `RateLimitsForAZoneUpdateARateLimitBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::RateLimitsForAZoneUpdateARateLimitBody,
            )
                -> types::builder::RateLimitsForAZoneUpdateARateLimitBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to
        /// `/zones/{zone_id}/rate_limits/{rate_limit_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                rate_limit_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let rate_limit_id = rate_limit_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::RateLimitsForAZoneUpdateARateLimitBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/rate_limits/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&rate_limit_id.to_string()),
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
                operation_id: "rate_limits_for_a_zone_update_a_rate_limit",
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

    ///Builder for [`Client::rate_limits_for_a_zone_delete_a_rate_limit`]
    ///
    ///[`Client::rate_limits_for_a_zone_delete_a_rate_limit`]: crate::Client::rate_limits_for_a_zone_delete_a_rate_limit
    #[derive(Debug, Clone)]
    pub struct RateLimitsForAZoneDeleteARateLimit<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FirewallIdentifier, String>,
        rate_limit_id: Result<types::FirewallRateLimitId, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> RateLimitsForAZoneDeleteARateLimit<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                rate_limit_id: Err("rate_limit_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `FirewallIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn rate_limit_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallRateLimitId>,
        {
            self.rate_limit_id = value.try_into().map_err(|_| {
                "conversion to `FirewallRateLimitId` for rate_limit_id failed".to_string()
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

        ///Sends a `DELETE` request to
        /// `/zones/{zone_id}/rate_limits/{rate_limit_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                rate_limit_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let rate_limit_id = rate_limit_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/rate_limits/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&rate_limit_id.to_string()),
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
                operation_id: "rate_limits_for_a_zone_delete_a_rate_limit",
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
