use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_cni`]
    ///
    ///[`Client::get_cni`]: crate::Client::get_cni
    #[derive(Debug, Clone)]
    pub struct GetCni<'a> {
        client: &'a crate::Client,
        account_id: Result<types::NscAccountTag, String>,
        cni: Result<::uuid::Uuid, String>,
    }
    impl<'a> GetCni<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                cni: Err("cni was not initialized".to_string()),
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

        pub fn cni<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::uuid::Uuid>,
        {
            self.cni = value
                .try_into()
                .map_err(|_| "conversion to `:: uuid :: Uuid` for cni failed".to_string());
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/cni/cnis/{cni}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                cni,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let cni = cni.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/cni/cnis/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&cni.to_string()),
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
                operation_id: "get_cni",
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

    ///Builder for [`Client::update_cni`]
    ///
    ///[`Client::update_cni`]: crate::Client::update_cni
    #[derive(Debug, Clone)]
    pub struct UpdateCni<'a> {
        client: &'a crate::Client,
        account_id: Result<types::NscAccountTag, String>,
        cni: Result<::uuid::Uuid, String>,
        body: Result<types::builder::NscCni, String>,
    }
    impl<'a> UpdateCni<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                cni: Err("cni was not initialized".to_string()),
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

        pub fn cni<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::uuid::Uuid>,
        {
            self.cni = value
                .try_into()
                .map_err(|_| "conversion to `:: uuid :: Uuid` for cni failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::NscCni>,
            <V as std::convert::TryInto<types::NscCni>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `NscCni` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(types::builder::NscCni) -> types::builder::NscCni,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/accounts/{account_id}/cni/cnis/{cni}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                cni,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let cni = cni.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::NscCni::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/cni/cnis/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&cni.to_string()),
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
                operation_id: "update_cni",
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

    ///Builder for [`Client::delete_cni`]
    ///
    ///[`Client::delete_cni`]: crate::Client::delete_cni
    #[derive(Debug, Clone)]
    pub struct DeleteCni<'a> {
        client: &'a crate::Client,
        account_id: Result<types::NscAccountTag, String>,
        cni: Result<::uuid::Uuid, String>,
    }
    impl<'a> DeleteCni<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                cni: Err("cni was not initialized".to_string()),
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

        pub fn cni<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::uuid::Uuid>,
        {
            self.cni = value
                .try_into()
                .map_err(|_| "conversion to `:: uuid :: Uuid` for cni failed".to_string());
            self
        }

        ///Sends a `DELETE` request to `/accounts/{account_id}/cni/cnis/{cni}`
        pub async fn send(self) -> Result<ResponseValue<()>, Error<()>> {
            let Self {
                client,
                account_id,
                cni,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let cni = cni.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/cni/cnis/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&cni.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client.client.delete(url).headers(header_map).build()?;
            let info = OperationInfo {
                operation_id: "delete_cni",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => Ok(ResponseValue::empty(response)),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
