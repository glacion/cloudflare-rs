use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::list_cnis`]
    ///
    ///[`Client::list_cnis`]: crate::Client::list_cnis
    #[derive(Debug, Clone)]
    pub struct ListCnis<'a> {
        client: &'a crate::Client,
        account_id: Result<types::NscAccountTag, String>,
        cursor: Result<Option<i32>, String>,
        limit: Result<Option<u64>, String>,
        slot: Result<Option<::std::string::String>, String>,
        tunnel_id: Result<Option<::std::string::String>, String>,
    }
    impl<'a> ListCnis<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                cursor: Ok(None),
                limit: Ok(None),
                slot: Ok(None),
                tunnel_id: Ok(None),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::NscAccountTag>,
        {
            self.account_id = value
                .try_into()
                .map_err(|_| "conversion to `NscAccountTag` for account_id failed".to_string());
            self
        }

        pub fn cursor<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.cursor = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for cursor failed".to_string());
            self
        }

        pub fn limit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<u64>,
        {
            self.limit = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `u64` for limit failed".to_string());
            self
        }

        pub fn slot<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.slot = value.try_into().map(Some).map_err(|_| {
                "conversion to `:: std :: string :: String` for slot failed".to_string()
            });
            self
        }

        pub fn tunnel_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.tunnel_id = value.try_into().map(Some).map_err(|_| {
                "conversion to `:: std :: string :: String` for tunnel_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/cni/cnis`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                cursor,
                limit,
                slot,
                tunnel_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let cursor = cursor.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let slot = slot.map_err(Error::InvalidRequest)?;
            let tunnel_id = tunnel_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/cni/cnis",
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
                .query(&progenitor_client::QueryParam::new("cursor", &cursor))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("slot", &slot))
                .query(&progenitor_client::QueryParam::new("tunnel_id", &tunnel_id))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "list_cnis",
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

    ///Builder for [`Client::create_cni`]
    ///
    ///[`Client::create_cni`]: crate::Client::create_cni
    #[derive(Debug, Clone)]
    pub struct CreateCni<'a> {
        client: &'a crate::Client,
        account_id: Result<types::NscAccountTag, String>,
        body: Result<types::builder::NscCniCreate, String>,
    }
    impl<'a> CreateCni<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::NscAccountTag>,
        {
            self.account_id = value
                .try_into()
                .map_err(|_| "conversion to `NscAccountTag` for account_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::NscCniCreate>,
            <V as std::convert::TryInto<types::NscCniCreate>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `NscCniCreate` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(types::builder::NscCniCreate) -> types::builder::NscCniCreate,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/cni/cnis`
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
                .and_then(|v| types::NscCniCreate::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/cni/cnis",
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
                operation_id: "create_cni",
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

mod by;

pub use by::*;
