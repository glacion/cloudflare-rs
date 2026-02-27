use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::magic_network_monitoring_rules_list_rules`]
    ///
    ///[`Client::magic_network_monitoring_rules_list_rules`]: crate::Client::magic_network_monitoring_rules_list_rules
    #[derive(Debug, Clone)]
    pub struct MagicNetworkMonitoringRulesListRules<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicVisibilityMnmAccountIdentifier, String>,
    }
    impl<'a> MagicNetworkMonitoringRulesListRules<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicVisibilityMnmAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `MagicVisibilityMnmAccountIdentifier` for account_id failed"
                    .to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/mnm/rules`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, account_id } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/mnm/rules",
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
                operation_id: "magic_network_monitoring_rules_list_rules",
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

    ///Builder for [`Client::magic_network_monitoring_rules_update_rules`]
    ///
    ///[`Client::magic_network_monitoring_rules_update_rules`]: crate::Client::magic_network_monitoring_rules_update_rules
    #[derive(Debug, Clone)]
    pub struct MagicNetworkMonitoringRulesUpdateRules<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicVisibilityMnmAccountIdentifier, String>,
        body: Result<types::builder::MagicNetworkMonitoringRulesUpdateRulesBody, String>,
    }
    impl<'a> MagicNetworkMonitoringRulesUpdateRules<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicVisibilityMnmAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `MagicVisibilityMnmAccountIdentifier` for account_id failed"
                    .to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicNetworkMonitoringRulesUpdateRulesBody>,
            <V as std::convert::TryInto<types::MagicNetworkMonitoringRulesUpdateRulesBody>>::Error:
                std::fmt::Display,
        {
            self . body = value . try_into () . map (From :: from) . map_err (| s | format ! ("conversion to `MagicNetworkMonitoringRulesUpdateRulesBody` for body failed: {}" , s)) ;
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::MagicNetworkMonitoringRulesUpdateRulesBody,
            )
                -> types::builder::MagicNetworkMonitoringRulesUpdateRulesBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/accounts/{account_id}/mnm/rules`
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
                    types::MagicNetworkMonitoringRulesUpdateRulesBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/mnm/rules",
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
                .put(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "magic_network_monitoring_rules_update_rules",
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

    ///Builder for [`Client::magic_network_monitoring_rules_create_rules`]
    ///
    ///[`Client::magic_network_monitoring_rules_create_rules`]: crate::Client::magic_network_monitoring_rules_create_rules
    #[derive(Debug, Clone)]
    pub struct MagicNetworkMonitoringRulesCreateRules<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicVisibilityMnmAccountIdentifier, String>,
        body: Result<types::builder::MagicNetworkMonitoringRulesCreateRulesBody, String>,
    }
    impl<'a> MagicNetworkMonitoringRulesCreateRules<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicVisibilityMnmAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `MagicVisibilityMnmAccountIdentifier` for account_id failed"
                    .to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicNetworkMonitoringRulesCreateRulesBody>,
            <V as std::convert::TryInto<types::MagicNetworkMonitoringRulesCreateRulesBody>>::Error:
                std::fmt::Display,
        {
            self . body = value . try_into () . map (From :: from) . map_err (| s | format ! ("conversion to `MagicNetworkMonitoringRulesCreateRulesBody` for body failed: {}" , s)) ;
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::MagicNetworkMonitoringRulesCreateRulesBody,
            )
                -> types::builder::MagicNetworkMonitoringRulesCreateRulesBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/mnm/rules`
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
                    types::MagicNetworkMonitoringRulesCreateRulesBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/mnm/rules",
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
                operation_id: "magic_network_monitoring_rules_create_rules",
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
