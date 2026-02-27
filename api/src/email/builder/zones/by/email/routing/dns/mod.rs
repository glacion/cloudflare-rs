use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::email_routing_settings_enable_email_routing_dns`]
    ///
    ///[`Client::email_routing_settings_enable_email_routing_dns`]: crate::Client::email_routing_settings_enable_email_routing_dns
    #[derive(Debug, Clone)]
    pub struct EmailRoutingSettingsEnableEmailRoutingDns<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::EmailIdentifier, String>,
        body: Result<types::EmailEmailSettingDnsRequestBody, String>,
    }
    impl<'a> EmailRoutingSettingsEnableEmailRoutingDns<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::EmailIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `EmailIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::EmailEmailSettingDnsRequestBody>,
        {
            self.body = value.try_into().map_err(|_| {
                "conversion to `EmailEmailSettingDnsRequestBody` for body failed".to_string()
            });
            self
        }

        ///Sends a `POST` request to `/zones/{zone_id}/email/routing/dns`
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
                "{}/zones/{}/email/routing/dns",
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
                operation_id: "email_routing_settings_enable_email_routing_dns",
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

    ///Builder for [`Client::email_routing_settings_disable_email_routing_dns`]
    ///
    ///[`Client::email_routing_settings_disable_email_routing_dns`]: crate::Client::email_routing_settings_disable_email_routing_dns
    #[derive(Debug, Clone)]
    pub struct EmailRoutingSettingsDisableEmailRoutingDns<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::EmailIdentifier, String>,
        body: Result<types::EmailEmailSettingDnsRequestBody, String>,
    }
    impl<'a> EmailRoutingSettingsDisableEmailRoutingDns<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::EmailIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `EmailIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::EmailEmailSettingDnsRequestBody>,
        {
            self.body = value.try_into().map_err(|_| {
                "conversion to `EmailEmailSettingDnsRequestBody` for body failed".to_string()
            });
            self
        }

        ///Sends a `DELETE` request to `/zones/{zone_id}/email/routing/dns`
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
                "{}/zones/{}/email/routing/dns",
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
                .delete(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "email_routing_settings_disable_email_routing_dns",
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

    ///Builder for [`Client::email_routing_settings_unlock_email_routing_dns`]
    ///
    ///[`Client::email_routing_settings_unlock_email_routing_dns`]: crate::Client::email_routing_settings_unlock_email_routing_dns
    #[derive(Debug, Clone)]
    pub struct EmailRoutingSettingsUnlockEmailRoutingDns<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::EmailIdentifier, String>,
        body: Result<types::EmailEmailSettingDnsRequestBody, String>,
    }
    impl<'a> EmailRoutingSettingsUnlockEmailRoutingDns<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::EmailIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `EmailIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::EmailEmailSettingDnsRequestBody>,
        {
            self.body = value.try_into().map_err(|_| {
                "conversion to `EmailEmailSettingDnsRequestBody` for body failed".to_string()
            });
            self
        }

        ///Sends a `PATCH` request to `/zones/{zone_id}/email/routing/dns`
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
                "{}/zones/{}/email/routing/dns",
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
                .patch(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "email_routing_settings_unlock_email_routing_dns",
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
