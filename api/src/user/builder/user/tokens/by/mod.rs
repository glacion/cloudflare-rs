use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::user_api_tokens_token_details`]
    ///
    ///[`Client::user_api_tokens_token_details`]: crate::Client::user_api_tokens_token_details
    #[derive(Debug, Clone)]
    pub struct UserApiTokensTokenDetails<'a> {
        client: &'a crate::Client,
        token_id: Result<types::IamTokenIdentifier, String>,
    }
    impl<'a> UserApiTokensTokenDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                token_id: Err("token_id was not initialized".to_string()),
            }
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

        ///Sends a `GET` request to `/user/tokens/{token_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, token_id } = self;
            let token_id = token_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/tokens/{}",
                client.baseurl,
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
                operation_id: "user_api_tokens_token_details",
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

    ///Builder for [`Client::user_api_tokens_update_token`]
    ///
    ///[`Client::user_api_tokens_update_token`]: crate::Client::user_api_tokens_update_token
    #[derive(Debug, Clone)]
    pub struct UserApiTokensUpdateToken<'a> {
        client: &'a crate::Client,
        token_id: Result<types::IamTokenIdentifier, String>,
        body: Result<types::builder::IamTokenBody, String>,
    }
    impl<'a> UserApiTokensUpdateToken<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                token_id: Err("token_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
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

        ///Sends a `PUT` request to `/user/tokens/{token_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                token_id,
                body,
            } = self;
            let token_id = token_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::IamTokenBody::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/tokens/{}",
                client.baseurl,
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
                operation_id: "user_api_tokens_update_token",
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

    ///Builder for [`Client::user_api_tokens_delete_token`]
    ///
    ///[`Client::user_api_tokens_delete_token`]: crate::Client::user_api_tokens_delete_token
    #[derive(Debug, Clone)]
    pub struct UserApiTokensDeleteToken<'a> {
        client: &'a crate::Client,
        token_id: Result<types::IamTokenIdentifier, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> UserApiTokensDeleteToken<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                token_id: Err("token_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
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
            V: std::convert::TryInto<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: serde_json :: Map < :: std :: string :: String , :: serde_json :: Value >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `DELETE` request to `/user/tokens/{token_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                token_id,
                body,
            } = self;
            let token_id = token_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/tokens/{}",
                client.baseurl,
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
                .delete(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "user_api_tokens_delete_token",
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

mod value;

pub use value::*;
