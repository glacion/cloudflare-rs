use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::rate_limits_for_a_zone_list_rate_limits`]
    ///
    ///[`Client::rate_limits_for_a_zone_list_rate_limits`]: crate::Client::rate_limits_for_a_zone_list_rate_limits
    #[derive(Debug, Clone)]
    pub struct RateLimitsForAZoneListRateLimits<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FirewallIdentifier, String>,
        page: Result<f64, String>,
        per_page: Result<f64, String>,
    }
    impl<'a> RateLimitsForAZoneListRateLimits<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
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

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `f64` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `f64` for per_page failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/rate_limits`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                page,
                per_page,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/rate_limits",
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
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "rate_limits_for_a_zone_list_rate_limits",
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

    ///Builder for [`Client::rate_limits_for_a_zone_create_a_rate_limit`]
    ///
    ///[`Client::rate_limits_for_a_zone_create_a_rate_limit`]: crate::Client::rate_limits_for_a_zone_create_a_rate_limit
    #[derive(Debug, Clone)]
    pub struct RateLimitsForAZoneCreateARateLimit<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FirewallIdentifier, String>,
        body: Result<types::builder::RateLimitsForAZoneCreateARateLimitBody, String>,
    }
    impl<'a> RateLimitsForAZoneCreateARateLimit<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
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

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RateLimitsForAZoneCreateARateLimitBody>,
            <V as std::convert::TryInto<types::RateLimitsForAZoneCreateARateLimitBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `RateLimitsForAZoneCreateARateLimitBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::RateLimitsForAZoneCreateARateLimitBody,
            )
                -> types::builder::RateLimitsForAZoneCreateARateLimitBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/zones/{zone_id}/rate_limits`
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
                    types::RateLimitsForAZoneCreateARateLimitBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/rate_limits",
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
                operation_id: "rate_limits_for_a_zone_create_a_rate_limit",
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
