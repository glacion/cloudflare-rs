use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::user_subscription_update_user_subscription`]
    ///
    ///[`Client::user_subscription_update_user_subscription`]: crate::Client::user_subscription_update_user_subscription
    #[derive(Debug, Clone)]
    pub struct UserSubscriptionUpdateUserSubscription<'a> {
        client: &'a crate::Client,
        identifier: Result<types::BillSubsApiSchemasIdentifier, String>,
        body: Result<types::builder::BillSubsApiSubscriptionV2, String>,
    }
    impl<'a> UserSubscriptionUpdateUserSubscription<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                identifier: Err("identifier was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn identifier<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::BillSubsApiSchemasIdentifier>,
        {
            self.identifier = value.try_into().map_err(|_| {
                "conversion to `BillSubsApiSchemasIdentifier` for identifier failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::BillSubsApiSubscriptionV2>,
            <V as std::convert::TryInto<types::BillSubsApiSubscriptionV2>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `BillSubsApiSubscriptionV2` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::BillSubsApiSubscriptionV2,
            ) -> types::builder::BillSubsApiSubscriptionV2,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/user/subscriptions/{identifier}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                identifier,
                body,
            } = self;
            let identifier = identifier.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::BillSubsApiSubscriptionV2::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/subscriptions/{}",
                client.baseurl,
                encode_path(&identifier.to_string()),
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
                operation_id: "user_subscription_update_user_subscription",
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

    ///Builder for [`Client::user_subscription_delete_user_subscription`]
    ///
    ///[`Client::user_subscription_delete_user_subscription`]: crate::Client::user_subscription_delete_user_subscription
    #[derive(Debug, Clone)]
    pub struct UserSubscriptionDeleteUserSubscription<'a> {
        client: &'a crate::Client,
        identifier: Result<types::BillSubsApiSchemasIdentifier, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> UserSubscriptionDeleteUserSubscription<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                identifier: Err("identifier was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn identifier<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::BillSubsApiSchemasIdentifier>,
        {
            self.identifier = value.try_into().map_err(|_| {
                "conversion to `BillSubsApiSchemasIdentifier` for identifier failed".to_string()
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

        ///Sends a `DELETE` request to `/user/subscriptions/{identifier}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                identifier,
                body,
            } = self;
            let identifier = identifier.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/subscriptions/{}",
                client.baseurl,
                encode_path(&identifier.to_string()),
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
                operation_id: "user_subscription_delete_user_subscription",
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
