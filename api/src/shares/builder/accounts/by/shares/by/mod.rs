use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::shares_get_by_id`]
    ///
    ///[`Client::shares_get_by_id`]: crate::Client::shares_get_by_id
    #[derive(Debug, Clone)]
    pub struct SharesGetById<'a> {
        client: &'a crate::Client,
        account_id: Result<types::ResourceSharingAccountId, String>,
        share_id: Result<types::ResourceSharingShareId, String>,
        include_recipient_counts: Result<bool, String>,
        include_resources: Result<bool, String>,
    }
    impl<'a> SharesGetById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                share_id: Err("share_id was not initialized".to_string()),
                include_recipient_counts: Err(
                    "include_recipient_counts was not initialized".to_string()
                ),
                include_resources: Err("include_resources was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingAccountId>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `ResourceSharingAccountId` for account_id failed".to_string()
            });
            self
        }

        pub fn share_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingShareId>,
        {
            self.share_id = value.try_into().map_err(|_| {
                "conversion to `ResourceSharingShareId` for share_id failed".to_string()
            });
            self
        }

        pub fn include_recipient_counts<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.include_recipient_counts = value.try_into().map_err(|_| {
                "conversion to `bool` for include_recipient_counts failed".to_string()
            });
            self
        }

        pub fn include_resources<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.include_resources = value
                .try_into()
                .map_err(|_| "conversion to `bool` for include_resources failed".to_string());
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/shares/{share_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                share_id,
                include_recipient_counts,
                include_resources,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let share_id = share_id.map_err(Error::InvalidRequest)?;
            let include_recipient_counts =
                include_recipient_counts.map_err(Error::InvalidRequest)?;
            let include_resources = include_resources.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/shares/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&share_id.to_string()),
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
                .query(&progenitor_client::QueryParam::new(
                    "include_recipient_counts",
                    &include_recipient_counts,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "include_resources",
                    &include_resources,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "shares_get_by_id",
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

    ///Builder for [`Client::share_update`]
    ///
    ///[`Client::share_update`]: crate::Client::share_update
    #[derive(Debug, Clone)]
    pub struct ShareUpdate<'a> {
        client: &'a crate::Client,
        account_id: Result<types::ResourceSharingAccountId, String>,
        share_id: Result<types::ResourceSharingShareId, String>,
        body: Result<types::builder::ResourceSharingUpdateShareRequest, String>,
    }
    impl<'a> ShareUpdate<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                share_id: Err("share_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingAccountId>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `ResourceSharingAccountId` for account_id failed".to_string()
            });
            self
        }

        pub fn share_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingShareId>,
        {
            self.share_id = value.try_into().map_err(|_| {
                "conversion to `ResourceSharingShareId` for share_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingUpdateShareRequest>,
            <V as std::convert::TryInto<types::ResourceSharingUpdateShareRequest>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `ResourceSharingUpdateShareRequest` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::ResourceSharingUpdateShareRequest,
            ) -> types::builder::ResourceSharingUpdateShareRequest,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/accounts/{account_id}/shares/{share_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                share_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let share_id = share_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::ResourceSharingUpdateShareRequest::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/shares/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&share_id.to_string()),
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
                operation_id: "share_update",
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
