use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::account_api_tokens_token_details`]
    ///
    ///[`Client::account_api_tokens_token_details`]: crate::Client::account_api_tokens_token_details
    #[derive(Debug, Clone)]
    pub struct AccountApiTokensTokenDetails<'a> {
        client: &'a crate::Client,
        account_id: Result<types::IamAccountIdentifier, String>,
        token_id: Result<types::IamTokenIdentifier, String>,
    }
    impl<'a> AccountApiTokensTokenDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                token_id: Err("token_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::IamAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `IamAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn token_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::IamTokenIdentifier>,
        {
            self.token_id = value
                .try_into()
                .map_err(|_| "conversion to `IamTokenIdentifier` for token_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/tokens/{token_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                token_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let token_id = token_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/tokens/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&token_id.to_string()),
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
                operation_id: "account_api_tokens_token_details",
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

    ///Builder for [`Client::account_api_tokens_update_token`]
    ///
    ///[`Client::account_api_tokens_update_token`]: crate::Client::account_api_tokens_update_token
    #[derive(Debug, Clone)]
    pub struct AccountApiTokensUpdateToken<'a> {
        client: &'a crate::Client,
        account_id: Result<types::IamAccountIdentifier, String>,
        token_id: Result<types::IamTokenIdentifier, String>,
        body: Result<types::builder::IamTokenBody, String>,
    }
    impl<'a> AccountApiTokensUpdateToken<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                token_id: Err("token_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::IamAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `IamAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn token_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::IamTokenIdentifier>,
        {
            self.token_id = value
                .try_into()
                .map_err(|_| "conversion to `IamTokenIdentifier` for token_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::IamTokenBody>,
            <V as std::convert::TryInto<types::IamTokenBody>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `IamTokenBody` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(types::builder::IamTokenBody) -> types::builder::IamTokenBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/accounts/{account_id}/tokens/{token_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                token_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let token_id = token_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::IamTokenBody::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/tokens/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&token_id.to_string()),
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
                operation_id: "account_api_tokens_update_token",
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
