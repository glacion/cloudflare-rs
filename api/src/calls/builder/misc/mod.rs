use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::calls_apps_retrieve_app_details`]
    ///
    ///[`Client::calls_apps_retrieve_app_details`]: crate::Client::calls_apps_retrieve_app_details
    #[derive(Debug, Clone)]
    pub struct CallsAppsRetrieveAppDetails<'a> {
        client: &'a crate::Client,
        account_id: Result<types::CallsAccountIdentifier, String>,
        app_id: Result<types::CallsIdentifier, String>,
    }
    impl<'a> CallsAppsRetrieveAppDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                app_id: Err("app_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `CallsAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn app_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsIdentifier>,
        {
            self.app_id = value
                .try_into()
                .map_err(|_| "conversion to `CallsIdentifier` for app_id failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/accounts/{account_id}/calls/apps/{app_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                app_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let app_id = app_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/calls/apps/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&app_id.to_string()),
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
                operation_id: "calls_apps_retrieve_app_details",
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

    ///Builder for [`Client::calls_apps_update_app_details`]
    ///
    ///[`Client::calls_apps_update_app_details`]: crate::Client::calls_apps_update_app_details
    #[derive(Debug, Clone)]
    pub struct CallsAppsUpdateAppDetails<'a> {
        client: &'a crate::Client,
        account_id: Result<types::CallsAccountIdentifier, String>,
        app_id: Result<types::CallsIdentifier, String>,
        body: Result<types::builder::CallsAppEditableFields, String>,
    }
    impl<'a> CallsAppsUpdateAppDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                app_id: Err("app_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `CallsAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn app_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsIdentifier>,
        {
            self.app_id = value
                .try_into()
                .map_err(|_| "conversion to `CallsIdentifier` for app_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsAppEditableFields>,
            <V as std::convert::TryInto<types::CallsAppEditableFields>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `CallsAppEditableFields` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::CallsAppEditableFields,
            ) -> types::builder::CallsAppEditableFields,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to
        /// `/accounts/{account_id}/calls/apps/{app_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                app_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let app_id = app_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::CallsAppEditableFields::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/calls/apps/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&app_id.to_string()),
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
                operation_id: "calls_apps_update_app_details",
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

    ///Builder for [`Client::calls_apps_delete_app`]
    ///
    ///[`Client::calls_apps_delete_app`]: crate::Client::calls_apps_delete_app
    #[derive(Debug, Clone)]
    pub struct CallsAppsDeleteApp<'a> {
        client: &'a crate::Client,
        account_id: Result<types::CallsAccountIdentifier, String>,
        app_id: Result<types::CallsIdentifier, String>,
    }
    impl<'a> CallsAppsDeleteApp<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                app_id: Err("app_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `CallsAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn app_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsIdentifier>,
        {
            self.app_id = value
                .try_into()
                .map_err(|_| "conversion to `CallsIdentifier` for app_id failed".to_string());
            self
        }

        ///Sends a `DELETE` request to
        /// `/accounts/{account_id}/calls/apps/{app_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                app_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let app_id = app_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/calls/apps/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&app_id.to_string()),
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
                operation_id: "calls_apps_delete_app",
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

    ///Builder for [`Client::calls_retrieve_turn_key_details`]
    ///
    ///[`Client::calls_retrieve_turn_key_details`]: crate::Client::calls_retrieve_turn_key_details
    #[derive(Debug, Clone)]
    pub struct CallsRetrieveTurnKeyDetails<'a> {
        client: &'a crate::Client,
        account_id: Result<types::CallsAccountIdentifier, String>,
        key_id: Result<types::CallsIdentifier, String>,
    }
    impl<'a> CallsRetrieveTurnKeyDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                key_id: Err("key_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `CallsAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn key_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsIdentifier>,
        {
            self.key_id = value
                .try_into()
                .map_err(|_| "conversion to `CallsIdentifier` for key_id failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/accounts/{account_id}/calls/turn_keys/{key_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                key_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let key_id = key_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/calls/turn_keys/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&key_id.to_string()),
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
                operation_id: "calls_retrieve_turn_key_details",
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

    ///Builder for [`Client::calls_update_turn_key`]
    ///
    ///[`Client::calls_update_turn_key`]: crate::Client::calls_update_turn_key
    #[derive(Debug, Clone)]
    pub struct CallsUpdateTurnKey<'a> {
        client: &'a crate::Client,
        account_id: Result<types::CallsAccountIdentifier, String>,
        key_id: Result<types::CallsIdentifier, String>,
        body: Result<types::builder::CallsTurnKeyEditableFields, String>,
    }
    impl<'a> CallsUpdateTurnKey<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                key_id: Err("key_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `CallsAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn key_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsIdentifier>,
        {
            self.key_id = value
                .try_into()
                .map_err(|_| "conversion to `CallsIdentifier` for key_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsTurnKeyEditableFields>,
            <V as std::convert::TryInto<types::CallsTurnKeyEditableFields>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `CallsTurnKeyEditableFields` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::CallsTurnKeyEditableFields,
            ) -> types::builder::CallsTurnKeyEditableFields,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to
        /// `/accounts/{account_id}/calls/turn_keys/{key_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                key_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let key_id = key_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::CallsTurnKeyEditableFields::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/calls/turn_keys/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&key_id.to_string()),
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
                operation_id: "calls_update_turn_key",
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

    ///Builder for [`Client::calls_delete_turn_key`]
    ///
    ///[`Client::calls_delete_turn_key`]: crate::Client::calls_delete_turn_key
    #[derive(Debug, Clone)]
    pub struct CallsDeleteTurnKey<'a> {
        client: &'a crate::Client,
        account_id: Result<types::CallsAccountIdentifier, String>,
        key_id: Result<types::CallsIdentifier, String>,
    }
    impl<'a> CallsDeleteTurnKey<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                key_id: Err("key_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `CallsAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn key_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CallsIdentifier>,
        {
            self.key_id = value
                .try_into()
                .map_err(|_| "conversion to `CallsIdentifier` for key_id failed".to_string());
            self
        }

        ///Sends a `DELETE` request to
        /// `/accounts/{account_id}/calls/turn_keys/{key_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                key_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let key_id = key_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/calls/turn_keys/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&key_id.to_string()),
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
                operation_id: "calls_delete_turn_key",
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
