use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::magic_sites_list_sites`]
    ///
    ///[`Client::magic_sites_list_sites`]: crate::Client::magic_sites_list_sites
    #[derive(Debug, Clone)]
    pub struct MagicSitesListSites<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicIdentifier, String>,
        connectorid: Result<types::MagicIdentifier, String>,
    }
    impl<'a> MagicSitesListSites<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                connectorid: Err("connectorid was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicIdentifier>,
        {
            self.account_id = value
                .try_into()
                .map_err(|_| "conversion to `MagicIdentifier` for account_id failed".to_string());
            self
        }

        pub fn connectorid<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicIdentifier>,
        {
            self.connectorid = value
                .try_into()
                .map_err(|_| "conversion to `MagicIdentifier` for connectorid failed".to_string());
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/magic/sites`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                connectorid,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let connectorid = connectorid.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/magic/sites",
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
                .query(&progenitor_client::QueryParam::new(
                    "connectorid",
                    &connectorid,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "magic_sites_list_sites",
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

    ///Builder for [`Client::magic_sites_create_site`]
    ///
    ///[`Client::magic_sites_create_site`]: crate::Client::magic_sites_create_site
    #[derive(Debug, Clone)]
    pub struct MagicSitesCreateSite<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicIdentifier, String>,
        body: Result<types::builder::MagicSitesAddSingleRequest, String>,
    }
    impl<'a> MagicSitesCreateSite<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicIdentifier>,
        {
            self.account_id = value
                .try_into()
                .map_err(|_| "conversion to `MagicIdentifier` for account_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicSitesAddSingleRequest>,
            <V as std::convert::TryInto<types::MagicSitesAddSingleRequest>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `MagicSitesAddSingleRequest` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::MagicSitesAddSingleRequest,
            ) -> types::builder::MagicSitesAddSingleRequest,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/magic/sites`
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
                    types::MagicSitesAddSingleRequest::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/magic/sites",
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
                operation_id: "magic_sites_create_site",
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
