use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::secrets_store_quota`]
    ///
    ///[`Client::secrets_store_quota`]: crate::Client::secrets_store_quota
    #[derive(Debug, Clone)]
    pub struct SecretsStoreQuota<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
    }
    impl<'a> SecretsStoreQuota<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/accounts/{account_id}/secrets_store/quota`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, account_id } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/quota",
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
                operation_id: "secrets_store_quota",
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

    ///Builder for [`Client::secrets_store_list`]
    ///
    ///[`Client::secrets_store_list`]: crate::Client::secrets_store_list
    #[derive(Debug, Clone)]
    pub struct SecretsStoreList<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
        direction: Result<types::SecretsStoreListDirection, String>,
        order: Result<types::SecretsStoreListOrder, String>,
        page: Result<u64, String>,
        per_page: Result<i64, String>,
    }
    impl<'a> SecretsStoreList<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                direction: Err("direction was not initialized".to_string()),
                order: Err("order was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn direction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreListDirection>,
        {
            self.direction = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreListDirection` for direction failed".to_string()
            });
            self
        }

        pub fn order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreListOrder>,
        {
            self.order = value
                .try_into()
                .map_err(|_| "conversion to `SecretsStoreListOrder` for order failed".to_string());
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<u64>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `u64` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `i64` for per_page failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/accounts/{account_id}/secrets_store/stores`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                direction,
                order,
                page,
                per_page,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let direction = direction.map_err(Error::InvalidRequest)?;
            let order = order.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/stores",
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
                .query(&progenitor_client::QueryParam::new("direction", &direction))
                .query(&progenitor_client::QueryParam::new("order", &order))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "secrets_store_list",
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

    ///Builder for [`Client::secrets_store_create`]
    ///
    ///[`Client::secrets_store_create`]: crate::Client::secrets_store_create
    #[derive(Debug, Clone)]
    pub struct SecretsStoreCreate<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
        body: Result<::std::vec::Vec<types::SecretsStoreCreateStoreObject>, String>,
    }
    impl<'a> SecretsStoreCreate<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::SecretsStoreCreateStoreObject>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < SecretsStoreCreateStoreObject >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `POST` request to
        /// `/accounts/{account_id}/secrets_store/stores`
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
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/stores",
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
                operation_id: "secrets_store_create",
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

    ///Builder for [`Client::secrets_store_delete_by_id`]
    ///
    ///[`Client::secrets_store_delete_by_id`]: crate::Client::secrets_store_delete_by_id
    #[derive(Debug, Clone)]
    pub struct SecretsStoreDeleteById<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
    }
    impl<'a> SecretsStoreDeleteById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        ///Sends a `DELETE` request to
        /// `/accounts/{account_id}/secrets_store/stores/{store_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                store_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/stores/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&store_id.to_string()),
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
                operation_id: "secrets_store_delete_by_id",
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

    ///Builder for [`Client::secrets_store_secrets_list`]
    ///
    ///[`Client::secrets_store_secrets_list`]: crate::Client::secrets_store_secrets_list
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSecretsList<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        direction: Result<types::SecretsStoreSecretsListDirection, String>,
        order: Result<types::SecretsStoreSecretsListOrder, String>,
        page: Result<u64, String>,
        per_page: Result<i64, String>,
        scopes: Result<::std::vec::Vec<types::SecretsStoreScopes>, String>,
        search: Result<::std::string::String, String>,
    }
    impl<'a> SecretsStoreSecretsList<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                direction: Err("direction was not initialized".to_string()),
                order: Err("order was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                scopes: Err("scopes was not initialized".to_string()),
                search: Err("search was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn direction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreSecretsListDirection>,
        {
            self.direction = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreSecretsListDirection` for direction failed".to_string()
            });
            self
        }

        pub fn order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreSecretsListOrder>,
        {
            self.order = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreSecretsListOrder` for order failed".to_string()
            });
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<u64>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `u64` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `i64` for per_page failed".to_string());
            self
        }

        pub fn scopes<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::SecretsStoreScopes>>,
        {
            self.scopes = value.try_into().map_err(|_| {
                "conversion to `:: std :: vec :: Vec < SecretsStoreScopes >` for scopes failed"
                    .to_string()
            });
            self
        }

        pub fn search<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.search = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for search failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/accounts/{account_id}/secrets_store/stores/{store_id}/secrets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                store_id,
                direction,
                order,
                page,
                per_page,
                scopes,
                search,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let direction = direction.map_err(Error::InvalidRequest)?;
            let order = order.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let scopes = scopes.map_err(Error::InvalidRequest)?;
            let search = search.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/stores/{}/secrets",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&store_id.to_string()),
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
                .query(&progenitor_client::QueryParam::new("direction", &direction))
                .query(&progenitor_client::QueryParam::new("order", &order))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("scopes", &scopes))
                .query(&progenitor_client::QueryParam::new("search", &search))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "secrets_store_secrets_list",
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

    ///Builder for [`Client::secrets_store_secret_create`]
    ///
    ///[`Client::secrets_store_secret_create`]: crate::Client::secrets_store_secret_create
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSecretCreate<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        body: Result<::std::vec::Vec<types::SecretsStoreCreateSecretObject>, String>,
    }
    impl<'a> SecretsStoreSecretCreate<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::SecretsStoreCreateSecretObject>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < SecretsStoreCreateSecretObject >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `POST` request to
        /// `/accounts/{account_id}/secrets_store/stores/{store_id}/secrets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                store_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/stores/{}/secrets",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&store_id.to_string()),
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
                operation_id: "secrets_store_secret_create",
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

    ///Builder for [`Client::secrets_store_delete_bulk`]
    ///
    ///[`Client::secrets_store_delete_bulk`]: crate::Client::secrets_store_delete_bulk
    #[derive(Debug, Clone)]
    pub struct SecretsStoreDeleteBulk<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        body: Result<::std::vec::Vec<types::SecretsStoreDeleteSecretObject>, String>,
    }
    impl<'a> SecretsStoreDeleteBulk<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::SecretsStoreDeleteSecretObject>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < SecretsStoreDeleteSecretObject >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `DELETE` request to
        /// `/accounts/{account_id}/secrets_store/stores/{store_id}/secrets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                store_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/stores/{}/secrets",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&store_id.to_string()),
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
                operation_id: "secrets_store_delete_bulk",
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

    ///Builder for [`Client::secrets_store_get_by_id`]
    ///
    ///[`Client::secrets_store_get_by_id`]: crate::Client::secrets_store_get_by_id
    #[derive(Debug, Clone)]
    pub struct SecretsStoreGetById<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        secret_id: Result<types::SecretsStoreIdentifier, String>,
    }
    impl<'a> SecretsStoreGetById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                secret_id: Err("secret_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn secret_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreIdentifier>,
        {
            self.secret_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreIdentifier` for secret_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/accounts/{account_id}/secrets_store/stores/{store_id}/secrets/
        /// {secret_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                store_id,
                secret_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let secret_id = secret_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/stores/{}/secrets/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&store_id.to_string()),
                encode_path(&secret_id.to_string()),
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
                operation_id: "secrets_store_get_by_id",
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

    ///Builder for [`Client::secrets_store_secret_delete_by_id`]
    ///
    ///[`Client::secrets_store_secret_delete_by_id`]: crate::Client::secrets_store_secret_delete_by_id
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSecretDeleteById<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        secret_id: Result<types::SecretsStoreIdentifier, String>,
    }
    impl<'a> SecretsStoreSecretDeleteById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                secret_id: Err("secret_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn secret_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreIdentifier>,
        {
            self.secret_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreIdentifier` for secret_id failed".to_string()
            });
            self
        }

        ///Sends a `DELETE` request to
        /// `/accounts/{account_id}/secrets_store/stores/{store_id}/secrets/
        /// {secret_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                store_id,
                secret_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let secret_id = secret_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/stores/{}/secrets/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&store_id.to_string()),
                encode_path(&secret_id.to_string()),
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
                operation_id: "secrets_store_secret_delete_by_id",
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

    ///Builder for [`Client::secrets_store_patch_by_id`]
    ///
    ///[`Client::secrets_store_patch_by_id`]: crate::Client::secrets_store_patch_by_id
    #[derive(Debug, Clone)]
    pub struct SecretsStorePatchById<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        secret_id: Result<types::SecretsStoreIdentifier, String>,
        body: Result<types::builder::SecretsStorePatchSecretObject, String>,
    }
    impl<'a> SecretsStorePatchById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                secret_id: Err("secret_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn secret_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreIdentifier>,
        {
            self.secret_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreIdentifier` for secret_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStorePatchSecretObject>,
            <V as std::convert::TryInto<types::SecretsStorePatchSecretObject>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `SecretsStorePatchSecretObject` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::SecretsStorePatchSecretObject,
            ) -> types::builder::SecretsStorePatchSecretObject,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to
        /// `/accounts/{account_id}/secrets_store/stores/{store_id}/secrets/
        /// {secret_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                store_id,
                secret_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let secret_id = secret_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::SecretsStorePatchSecretObject::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/stores/{}/secrets/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&store_id.to_string()),
                encode_path(&secret_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .patch(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "secrets_store_patch_by_id",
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

    ///Builder for [`Client::secrets_store_duplicate_by_id`]
    ///
    ///[`Client::secrets_store_duplicate_by_id`]: crate::Client::secrets_store_duplicate_by_id
    #[derive(Debug, Clone)]
    pub struct SecretsStoreDuplicateById<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecretsStoreAccountIdentifier, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        secret_id: Result<types::SecretsStoreIdentifier, String>,
        body: Result<types::builder::SecretsStoreDuplicateSecretObject, String>,
    }
    impl<'a> SecretsStoreDuplicateById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                secret_id: Err("secret_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn secret_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreIdentifier>,
        {
            self.secret_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreIdentifier` for secret_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreDuplicateSecretObject>,
            <V as std::convert::TryInto<types::SecretsStoreDuplicateSecretObject>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `SecretsStoreDuplicateSecretObject` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::SecretsStoreDuplicateSecretObject,
            ) -> types::builder::SecretsStoreDuplicateSecretObject,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to
        /// `/accounts/{account_id}/secrets_store/stores/{store_id}/secrets/
        /// {secret_id}/duplicate`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                store_id,
                secret_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let secret_id = secret_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::SecretsStoreDuplicateSecretObject::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secrets_store/stores/{}/secrets/{}/duplicate",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&store_id.to_string()),
                encode_path(&secret_id.to_string()),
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
                operation_id: "secrets_store_duplicate_by_id",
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

    ///Builder for [`Client::secrets_store_system_delete_by_id`]
    ///
    ///[`Client::secrets_store_system_delete_by_id`]: crate::Client::secrets_store_system_delete_by_id
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSystemDeleteById<'a> {
        client: &'a crate::Client,
        account_tag: Result<types::SecretsStoreAccountTag, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
    }
    impl<'a> SecretsStoreSystemDeleteById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_tag: Err("account_tag was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
            }
        }

        pub fn account_tag<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountTag>,
        {
            self.account_tag = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountTag` for account_tag failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        ///Sends a `DELETE` request to
        /// `/system/accounts/{account_tag}/stores/{store_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_tag,
                store_id,
            } = self;
            let account_tag = account_tag.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/system/accounts/{}/stores/{}",
                client.baseurl,
                encode_path(&account_tag.to_string()),
                encode_path(&store_id.to_string()),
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
                operation_id: "secrets_store_system_delete_by_id",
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

    ///Builder for [`Client::secrets_store_system_secrets_list`]
    ///
    ///[`Client::secrets_store_system_secrets_list`]: crate::Client::secrets_store_system_secrets_list
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSystemSecretsList<'a> {
        client: &'a crate::Client,
        account_tag: Result<types::SecretsStoreAccountTag, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        direction: Result<types::SecretsStoreSystemSecretsListDirection, String>,
        order: Result<types::SecretsStoreSystemSecretsListOrder, String>,
        page: Result<u64, String>,
        per_page: Result<i64, String>,
        scopes: Result<::std::vec::Vec<types::SecretsStoreScopes>, String>,
        search: Result<::std::string::String, String>,
    }
    impl<'a> SecretsStoreSystemSecretsList<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_tag: Err("account_tag was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                direction: Err("direction was not initialized".to_string()),
                order: Err("order was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                scopes: Err("scopes was not initialized".to_string()),
                search: Err("search was not initialized".to_string()),
            }
        }

        pub fn account_tag<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountTag>,
        {
            self.account_tag = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountTag` for account_tag failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn direction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreSystemSecretsListDirection>,
        {
            self.direction = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreSystemSecretsListDirection` for direction failed"
                    .to_string()
            });
            self
        }

        pub fn order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreSystemSecretsListOrder>,
        {
            self.order = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreSystemSecretsListOrder` for order failed".to_string()
            });
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<u64>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `u64` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `i64` for per_page failed".to_string());
            self
        }

        pub fn scopes<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::SecretsStoreScopes>>,
        {
            self.scopes = value.try_into().map_err(|_| {
                "conversion to `:: std :: vec :: Vec < SecretsStoreScopes >` for scopes failed"
                    .to_string()
            });
            self
        }

        pub fn search<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.search = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for search failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/system/accounts/{account_tag}/stores/{store_id}/secrets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_tag,
                store_id,
                direction,
                order,
                page,
                per_page,
                scopes,
                search,
            } = self;
            let account_tag = account_tag.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let direction = direction.map_err(Error::InvalidRequest)?;
            let order = order.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let scopes = scopes.map_err(Error::InvalidRequest)?;
            let search = search.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/system/accounts/{}/stores/{}/secrets",
                client.baseurl,
                encode_path(&account_tag.to_string()),
                encode_path(&store_id.to_string()),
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
                .query(&progenitor_client::QueryParam::new("direction", &direction))
                .query(&progenitor_client::QueryParam::new("order", &order))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("scopes", &scopes))
                .query(&progenitor_client::QueryParam::new("search", &search))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "secrets_store_system_secrets_list",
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

    ///Builder for [`Client::secrets_store_system_secret_create`]
    ///
    ///[`Client::secrets_store_system_secret_create`]: crate::Client::secrets_store_system_secret_create
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSystemSecretCreate<'a> {
        client: &'a crate::Client,
        account_tag: Result<types::SecretsStoreAccountTag, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        body: Result<::std::vec::Vec<types::SecretsStoreCreateSecretObject>, String>,
    }
    impl<'a> SecretsStoreSystemSecretCreate<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_tag: Err("account_tag was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn account_tag<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountTag>,
        {
            self.account_tag = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountTag` for account_tag failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::SecretsStoreCreateSecretObject>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < SecretsStoreCreateSecretObject >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `POST` request to
        /// `/system/accounts/{account_tag}/stores/{store_id}/secrets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_tag,
                store_id,
                body,
            } = self;
            let account_tag = account_tag.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/system/accounts/{}/stores/{}/secrets",
                client.baseurl,
                encode_path(&account_tag.to_string()),
                encode_path(&store_id.to_string()),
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
                operation_id: "secrets_store_system_secret_create",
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

    ///Builder for [`Client::secrets_store_system_delete_bulk`]
    ///
    ///[`Client::secrets_store_system_delete_bulk`]: crate::Client::secrets_store_system_delete_bulk
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSystemDeleteBulk<'a> {
        client: &'a crate::Client,
        account_tag: Result<types::SecretsStoreAccountTag, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        body: Result<::std::vec::Vec<types::SecretsStoreDeleteSecretObject>, String>,
    }
    impl<'a> SecretsStoreSystemDeleteBulk<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_tag: Err("account_tag was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn account_tag<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountTag>,
        {
            self.account_tag = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountTag` for account_tag failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::SecretsStoreDeleteSecretObject>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < SecretsStoreDeleteSecretObject >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `DELETE` request to
        /// `/system/accounts/{account_tag}/stores/{store_id}/secrets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_tag,
                store_id,
                body,
            } = self;
            let account_tag = account_tag.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/system/accounts/{}/stores/{}/secrets",
                client.baseurl,
                encode_path(&account_tag.to_string()),
                encode_path(&store_id.to_string()),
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
                operation_id: "secrets_store_system_delete_bulk",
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

    ///Builder for [`Client::secrets_store_system_get_by_id`]
    ///
    ///[`Client::secrets_store_system_get_by_id`]: crate::Client::secrets_store_system_get_by_id
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSystemGetById<'a> {
        client: &'a crate::Client,
        account_tag: Result<types::SecretsStoreAccountTag, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        secret_id: Result<types::SecretsStoreIdentifier, String>,
    }
    impl<'a> SecretsStoreSystemGetById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_tag: Err("account_tag was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                secret_id: Err("secret_id was not initialized".to_string()),
            }
        }

        pub fn account_tag<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountTag>,
        {
            self.account_tag = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountTag` for account_tag failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn secret_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreIdentifier>,
        {
            self.secret_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreIdentifier` for secret_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/system/accounts/{account_tag}/stores/{store_id}/secrets/
        /// {secret_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_tag,
                store_id,
                secret_id,
            } = self;
            let account_tag = account_tag.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let secret_id = secret_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/system/accounts/{}/stores/{}/secrets/{}",
                client.baseurl,
                encode_path(&account_tag.to_string()),
                encode_path(&store_id.to_string()),
                encode_path(&secret_id.to_string()),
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
                operation_id: "secrets_store_system_get_by_id",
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

    ///Builder for [`Client::secrets_store_system_secret_delete_by_id`]
    ///
    ///[`Client::secrets_store_system_secret_delete_by_id`]: crate::Client::secrets_store_system_secret_delete_by_id
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSystemSecretDeleteById<'a> {
        client: &'a crate::Client,
        account_tag: Result<types::SecretsStoreAccountTag, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        secret_id: Result<types::SecretsStoreIdentifier, String>,
    }
    impl<'a> SecretsStoreSystemSecretDeleteById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_tag: Err("account_tag was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                secret_id: Err("secret_id was not initialized".to_string()),
            }
        }

        pub fn account_tag<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountTag>,
        {
            self.account_tag = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountTag` for account_tag failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn secret_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreIdentifier>,
        {
            self.secret_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreIdentifier` for secret_id failed".to_string()
            });
            self
        }

        ///Sends a `DELETE` request to
        /// `/system/accounts/{account_tag}/stores/{store_id}/secrets/
        /// {secret_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_tag,
                store_id,
                secret_id,
            } = self;
            let account_tag = account_tag.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let secret_id = secret_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/system/accounts/{}/stores/{}/secrets/{}",
                client.baseurl,
                encode_path(&account_tag.to_string()),
                encode_path(&store_id.to_string()),
                encode_path(&secret_id.to_string()),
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
                operation_id: "secrets_store_system_secret_delete_by_id",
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

    ///Builder for [`Client::secrets_store_system_patch_by_id`]
    ///
    ///[`Client::secrets_store_system_patch_by_id`]: crate::Client::secrets_store_system_patch_by_id
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSystemPatchById<'a> {
        client: &'a crate::Client,
        account_tag: Result<types::SecretsStoreAccountTag, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        secret_id: Result<types::SecretsStoreIdentifier, String>,
        body: Result<types::builder::SecretsStorePatchSecretObject, String>,
    }
    impl<'a> SecretsStoreSystemPatchById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_tag: Err("account_tag was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                secret_id: Err("secret_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_tag<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountTag>,
        {
            self.account_tag = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountTag` for account_tag failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn secret_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreIdentifier>,
        {
            self.secret_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreIdentifier` for secret_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStorePatchSecretObject>,
            <V as std::convert::TryInto<types::SecretsStorePatchSecretObject>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `SecretsStorePatchSecretObject` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::SecretsStorePatchSecretObject,
            ) -> types::builder::SecretsStorePatchSecretObject,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to
        /// `/system/accounts/{account_tag}/stores/{store_id}/secrets/
        /// {secret_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_tag,
                store_id,
                secret_id,
                body,
            } = self;
            let account_tag = account_tag.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let secret_id = secret_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::SecretsStorePatchSecretObject::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/system/accounts/{}/stores/{}/secrets/{}",
                client.baseurl,
                encode_path(&account_tag.to_string()),
                encode_path(&store_id.to_string()),
                encode_path(&secret_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .patch(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "secrets_store_system_patch_by_id",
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

    ///Builder for [`Client::secrets_store_system_duplicate_by_id`]
    ///
    ///[`Client::secrets_store_system_duplicate_by_id`]: crate::Client::secrets_store_system_duplicate_by_id
    #[derive(Debug, Clone)]
    pub struct SecretsStoreSystemDuplicateById<'a> {
        client: &'a crate::Client,
        account_tag: Result<types::SecretsStoreAccountTag, String>,
        store_id: Result<types::SecretsStoreStoreIdentifier, String>,
        secret_id: Result<types::SecretsStoreIdentifier, String>,
        body: Result<types::builder::SecretsStoreDuplicateSecretObject, String>,
    }
    impl<'a> SecretsStoreSystemDuplicateById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_tag: Err("account_tag was not initialized".to_string()),
                store_id: Err("store_id was not initialized".to_string()),
                secret_id: Err("secret_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_tag<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreAccountTag>,
        {
            self.account_tag = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreAccountTag` for account_tag failed".to_string()
            });
            self
        }

        pub fn store_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreStoreIdentifier>,
        {
            self.store_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreStoreIdentifier` for store_id failed".to_string()
            });
            self
        }

        pub fn secret_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreIdentifier>,
        {
            self.secret_id = value.try_into().map_err(|_| {
                "conversion to `SecretsStoreIdentifier` for secret_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecretsStoreDuplicateSecretObject>,
            <V as std::convert::TryInto<types::SecretsStoreDuplicateSecretObject>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `SecretsStoreDuplicateSecretObject` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::SecretsStoreDuplicateSecretObject,
            ) -> types::builder::SecretsStoreDuplicateSecretObject,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to
        /// `/system/accounts/{account_tag}/stores/{store_id}/secrets/
        /// {secret_id}/duplicate`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_tag,
                store_id,
                secret_id,
                body,
            } = self;
            let account_tag = account_tag.map_err(Error::InvalidRequest)?;
            let store_id = store_id.map_err(Error::InvalidRequest)?;
            let secret_id = secret_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::SecretsStoreDuplicateSecretObject::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/system/accounts/{}/stores/{}/secrets/{}/duplicate",
                client.baseurl,
                encode_path(&account_tag.to_string()),
                encode_path(&store_id.to_string()),
                encode_path(&secret_id.to_string()),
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
                operation_id: "secrets_store_system_duplicate_by_id",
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
