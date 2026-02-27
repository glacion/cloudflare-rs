use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::smart_shield_settings_get_cache_reserve_clear`]
    ///
    ///[`Client::smart_shield_settings_get_cache_reserve_clear`]: crate::Client::smart_shield_settings_get_cache_reserve_clear
    #[derive(Debug, Clone)]
    pub struct SmartShieldSettingsGetCacheReserveClear<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SmartshieldIdentifier, String>,
    }
    impl<'a> SmartShieldSettingsGetCacheReserveClear<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for zone_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/smart_shield/cache_reserve_clear`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, zone_id } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/smart_shield/cache_reserve_clear",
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
                operation_id: "smart_shield_settings_get_cache_reserve_clear",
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

    ///Builder for [`Client::smart_shield_settings_start_cache_reserve_clear`]
    ///
    ///[`Client::smart_shield_settings_start_cache_reserve_clear`]: crate::Client::smart_shield_settings_start_cache_reserve_clear
    #[derive(Debug, Clone)]
    pub struct SmartShieldSettingsStartCacheReserveClear<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SmartshieldIdentifier, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> SmartShieldSettingsStartCacheReserveClear<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for zone_id failed".to_string()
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

        ///Sends a `POST` request to
        /// `/zones/{zone_id}/smart_shield/cache_reserve_clear`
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
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/smart_shield/cache_reserve_clear",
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
                operation_id: "smart_shield_settings_start_cache_reserve_clear",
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

    ///Builder for [`Client::smart_shield_list_health_checks`]
    ///
    ///[`Client::smart_shield_list_health_checks`]: crate::Client::smart_shield_list_health_checks
    #[derive(Debug, Clone)]
    pub struct SmartShieldListHealthChecks<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SmartshieldIdentifier, String>,
        page: Result<f64, String>,
        per_page: Result<f64, String>,
    }
    impl<'a> SmartShieldListHealthChecks<'a> {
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
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for zone_id failed".to_string()
            });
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

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/smart_shield/healthchecks`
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
                "{}/zones/{}/smart_shield/healthchecks",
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
                operation_id: "smart_shield_list_health_checks",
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

    ///Builder for [`Client::smart_shield_create_health_check`]
    ///
    ///[`Client::smart_shield_create_health_check`]: crate::Client::smart_shield_create_health_check
    #[derive(Debug, Clone)]
    pub struct SmartShieldCreateHealthCheck<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SmartshieldIdentifier, String>,
        body: Result<types::builder::SmartshieldQueryHealthcheck, String>,
    }
    impl<'a> SmartShieldCreateHealthCheck<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldQueryHealthcheck>,
            <V as std::convert::TryInto<types::SmartshieldQueryHealthcheck>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `SmartshieldQueryHealthcheck` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::SmartshieldQueryHealthcheck,
            ) -> types::builder::SmartshieldQueryHealthcheck,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to
        /// `/zones/{zone_id}/smart_shield/healthchecks`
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
                    types::SmartshieldQueryHealthcheck::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/smart_shield/healthchecks",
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
                operation_id: "smart_shield_create_health_check",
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

    ///Builder for [`Client::smart_shield_health_check_details`]
    ///
    ///[`Client::smart_shield_health_check_details`]: crate::Client::smart_shield_health_check_details
    #[derive(Debug, Clone)]
    pub struct SmartShieldHealthCheckDetails<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SmartshieldIdentifier, String>,
        healthcheck_id: Result<types::SmartshieldIdentifier, String>,
    }
    impl<'a> SmartShieldHealthCheckDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                healthcheck_id: Err("healthcheck_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn healthcheck_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.healthcheck_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for healthcheck_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/smart_shield/healthchecks/{healthcheck_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                healthcheck_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let healthcheck_id = healthcheck_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/smart_shield/healthchecks/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&healthcheck_id.to_string()),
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
                operation_id: "smart_shield_health_check_details",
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

    ///Builder for [`Client::smart_shield_update_health_check`]
    ///
    ///[`Client::smart_shield_update_health_check`]: crate::Client::smart_shield_update_health_check
    #[derive(Debug, Clone)]
    pub struct SmartShieldUpdateHealthCheck<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SmartshieldIdentifier, String>,
        healthcheck_id: Result<types::SmartshieldIdentifier, String>,
        body: Result<types::builder::SmartshieldSingleHcResponse, String>,
    }
    impl<'a> SmartShieldUpdateHealthCheck<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                healthcheck_id: Err("healthcheck_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn healthcheck_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.healthcheck_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for healthcheck_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldSingleHcResponse>,
            <V as std::convert::TryInto<types::SmartshieldSingleHcResponse>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `SmartshieldSingleHcResponse` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::SmartshieldSingleHcResponse,
            ) -> types::builder::SmartshieldSingleHcResponse,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to
        /// `/zones/{zone_id}/smart_shield/healthchecks/{healthcheck_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                healthcheck_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let healthcheck_id = healthcheck_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::SmartshieldSingleHcResponse::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/smart_shield/healthchecks/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&healthcheck_id.to_string()),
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
                operation_id: "smart_shield_update_health_check",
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

    ///Builder for [`Client::smart_shield_delete_health_check`]
    ///
    ///[`Client::smart_shield_delete_health_check`]: crate::Client::smart_shield_delete_health_check
    #[derive(Debug, Clone)]
    pub struct SmartShieldDeleteHealthCheck<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SmartshieldIdentifier, String>,
        healthcheck_id: Result<types::SmartshieldIdentifier, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> SmartShieldDeleteHealthCheck<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                healthcheck_id: Err("healthcheck_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn healthcheck_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.healthcheck_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for healthcheck_id failed".to_string()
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
        /// `/zones/{zone_id}/smart_shield/healthchecks/{healthcheck_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                healthcheck_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let healthcheck_id = healthcheck_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/smart_shield/healthchecks/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&healthcheck_id.to_string()),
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
                operation_id: "smart_shield_delete_health_check",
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

    ///Builder for [`Client::smart_shield_patch_health_check`]
    ///
    ///[`Client::smart_shield_patch_health_check`]: crate::Client::smart_shield_patch_health_check
    #[derive(Debug, Clone)]
    pub struct SmartShieldPatchHealthCheck<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SmartshieldIdentifier, String>,
        healthcheck_id: Result<types::SmartshieldIdentifier, String>,
        body: Result<types::builder::SmartshieldQueryHealthcheck, String>,
    }
    impl<'a> SmartShieldPatchHealthCheck<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                healthcheck_id: Err("healthcheck_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn healthcheck_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldIdentifier>,
        {
            self.healthcheck_id = value.try_into().map_err(|_| {
                "conversion to `SmartshieldIdentifier` for healthcheck_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SmartshieldQueryHealthcheck>,
            <V as std::convert::TryInto<types::SmartshieldQueryHealthcheck>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `SmartshieldQueryHealthcheck` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::SmartshieldQueryHealthcheck,
            ) -> types::builder::SmartshieldQueryHealthcheck,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to
        /// `/zones/{zone_id}/smart_shield/healthchecks/{healthcheck_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                healthcheck_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let healthcheck_id = healthcheck_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::SmartshieldQueryHealthcheck::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/smart_shield/healthchecks/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&healthcheck_id.to_string()),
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
                operation_id: "smart_shield_patch_health_check",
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
