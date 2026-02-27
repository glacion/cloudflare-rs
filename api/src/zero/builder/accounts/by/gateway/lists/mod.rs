use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::zero_trust_lists_list_zero_trust_lists`]
    ///
    ///[`Client::zero_trust_lists_list_zero_trust_lists`]: crate::Client::zero_trust_lists_list_zero_trust_lists
    #[derive(Debug, Clone)]
    pub struct ZeroTrustListsListZeroTrustLists<'a> {
        client: &'a crate::Client,
        account_id: Result<types::ZeroTrustGatewaySchemasIdentifier, String>,
        type_: Result<types::ZeroTrustGatewaySchemasType, String>,
    }
    impl<'a> ZeroTrustListsListZeroTrustLists<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                type_: Err("type_ was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZeroTrustGatewaySchemasIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `ZeroTrustGatewaySchemasIdentifier` for account_id failed"
                    .to_string()
            });
            self
        }

        pub fn type_<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZeroTrustGatewaySchemasType>,
        {
            self.type_ = value.try_into().map_err(|_| {
                "conversion to `ZeroTrustGatewaySchemasType` for type_ failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/gateway/lists`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                type_,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let type_ = type_.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/gateway/lists",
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
                .query(&progenitor_client::QueryParam::new("type", &type_))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "zero_trust_lists_list_zero_trust_lists",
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

    ///Builder for [`Client::zero_trust_lists_create_zero_trust_list`]
    ///
    ///[`Client::zero_trust_lists_create_zero_trust_list`]: crate::Client::zero_trust_lists_create_zero_trust_list
    #[derive(Debug, Clone)]
    pub struct ZeroTrustListsCreateZeroTrustList<'a> {
        client: &'a crate::Client,
        account_id: Result<types::ZeroTrustGatewaySchemasIdentifier, String>,
        body: Result<types::builder::ZeroTrustListsCreateZeroTrustListBody, String>,
    }
    impl<'a> ZeroTrustListsCreateZeroTrustList<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZeroTrustGatewaySchemasIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `ZeroTrustGatewaySchemasIdentifier` for account_id failed"
                    .to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZeroTrustListsCreateZeroTrustListBody>,
            <V as std::convert::TryInto<types::ZeroTrustListsCreateZeroTrustListBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `ZeroTrustListsCreateZeroTrustListBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::ZeroTrustListsCreateZeroTrustListBody,
            )
                -> types::builder::ZeroTrustListsCreateZeroTrustListBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/gateway/lists`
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
                    types::ZeroTrustListsCreateZeroTrustListBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/gateway/lists",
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
                operation_id: "zero_trust_lists_create_zero_trust_list",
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
