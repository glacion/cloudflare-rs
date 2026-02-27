use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::devices_get_default_device_settings_policy`]
    ///
    ///[`Client::devices_get_default_device_settings_policy`]: crate::Client::devices_get_default_device_settings_policy
    #[derive(Debug, Clone)]
    pub struct DevicesGetDefaultDeviceSettingsPolicy<'a> {
        client: &'a crate::Client,
        account_id: Result<types::TeamsDevicesIdentifier, String>,
    }
    impl<'a> DevicesGetDefaultDeviceSettingsPolicy<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::TeamsDevicesIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `TeamsDevicesIdentifier` for account_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/devices/policy`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, account_id } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/devices/policy",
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
                operation_id: "devices_get_default_device_settings_policy",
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

    ///Builder for [`Client::devices_create_device_settings_policy`]
    ///
    ///[`Client::devices_create_device_settings_policy`]: crate::Client::devices_create_device_settings_policy
    #[derive(Debug, Clone)]
    pub struct DevicesCreateDeviceSettingsPolicy<'a> {
        client: &'a crate::Client,
        account_id: Result<types::TeamsDevicesIdentifier, String>,
        body: Result<types::builder::DevicesCreateDeviceSettingsPolicyBody, String>,
    }
    impl<'a> DevicesCreateDeviceSettingsPolicy<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::TeamsDevicesIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `TeamsDevicesIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DevicesCreateDeviceSettingsPolicyBody>,
            <V as std::convert::TryInto<types::DevicesCreateDeviceSettingsPolicyBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `DevicesCreateDeviceSettingsPolicyBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::DevicesCreateDeviceSettingsPolicyBody,
            )
                -> types::builder::DevicesCreateDeviceSettingsPolicyBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/devices/policy`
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
                    types::DevicesCreateDeviceSettingsPolicyBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/devices/policy",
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
                operation_id: "devices_create_device_settings_policy",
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

    ///Builder for [`Client::devices_update_default_device_settings_policy`]
    ///
    ///[`Client::devices_update_default_device_settings_policy`]: crate::Client::devices_update_default_device_settings_policy
    #[derive(Debug, Clone)]
    pub struct DevicesUpdateDefaultDeviceSettingsPolicy<'a> {
        client: &'a crate::Client,
        account_id: Result<types::TeamsDevicesIdentifier, String>,
        body: Result<types::builder::DevicesUpdateDefaultDeviceSettingsPolicyBody, String>,
    }
    impl<'a> DevicesUpdateDefaultDeviceSettingsPolicy<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::TeamsDevicesIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `TeamsDevicesIdentifier` for account_id failed".to_string()
            });
            self
        }        pub fn body < V > (mut self , value : V) -> Self where V : std :: convert :: TryInto < types :: DevicesUpdateDefaultDeviceSettingsPolicyBody > , < V as std :: convert :: TryInto < types :: DevicesUpdateDefaultDeviceSettingsPolicyBody >> :: Error : std :: fmt :: Display ,{
            self . body = value . try_into () . map (From :: from) . map_err (| s | format ! ("conversion to `DevicesUpdateDefaultDeviceSettingsPolicyBody` for body failed: {}" , s)) ;
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::DevicesUpdateDefaultDeviceSettingsPolicyBody,
            )
                -> types::builder::DevicesUpdateDefaultDeviceSettingsPolicyBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to `/accounts/{account_id}/devices/policy`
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
                    types::DevicesUpdateDefaultDeviceSettingsPolicyBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/devices/policy",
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
                .patch(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "devices_update_default_device_settings_policy",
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
