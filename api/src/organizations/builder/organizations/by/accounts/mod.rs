use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::organizations_get_accounts`]
    ///
    ///[`Client::organizations_get_accounts`]: crate::Client::organizations_get_accounts
    #[derive(Debug, Clone)]
    pub struct OrganizationsGetAccounts<'a> {
        client: &'a crate::Client,
        organization_id: Result<types::OrganizationsApiOrganizationId, String>,
        account_pubname: Result<::std::string::String, String>,
        account_pubname_contains: Result<::std::string::String, String>,
        account_pubname_ends_with: Result<::std::string::String, String>,
        account_pubname_starts_with: Result<::std::string::String, String>,
        name: Result<::std::string::String, String>,
        name_contains: Result<::std::string::String, String>,
        name_ends_with: Result<::std::string::String, String>,
        name_starts_with: Result<::std::string::String, String>,
        page_size: Result<i64, String>,
        page_token: Result<::std::string::String, String>,
    }
    impl<'a> OrganizationsGetAccounts<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                organization_id: Err("organization_id was not initialized".to_string()),
                account_pubname: Err("account_pubname was not initialized".to_string()),
                account_pubname_contains: Err(
                    "account_pubname_contains was not initialized".to_string()
                ),
                account_pubname_ends_with: Err(
                    "account_pubname_ends_with was not initialized".to_string()
                ),
                account_pubname_starts_with: Err(
                    "account_pubname_starts_with was not initialized".to_string()
                ),
                name: Err("name was not initialized".to_string()),
                name_contains: Err("name_contains was not initialized".to_string()),
                name_ends_with: Err("name_ends_with was not initialized".to_string()),
                name_starts_with: Err("name_starts_with was not initialized".to_string()),
                page_size: Err("page_size was not initialized".to_string()),
                page_token: Err("page_token was not initialized".to_string()),
            }
        }

        pub fn organization_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::OrganizationsApiOrganizationId>,
        {
            self.organization_id = value.try_into().map_err(|_| {
                "conversion to `OrganizationsApiOrganizationId` for organization_id failed"
                    .to_string()
            });
            self
        }

        pub fn account_pubname<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.account_pubname = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for account_pubname failed".to_string()
            });
            self
        }

        pub fn account_pubname_contains<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.account_pubname_contains = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for account_pubname_contains failed"
                    .to_string()
            });
            self
        }

        pub fn account_pubname_ends_with<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self . account_pubname_ends_with = value . try_into () . map_err (| _ | "conversion to `:: std :: string :: String` for account_pubname_ends_with failed" . to_string ()) ;
            self
        }

        pub fn account_pubname_starts_with<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self . account_pubname_starts_with = value . try_into () . map_err (| _ | "conversion to `:: std :: string :: String` for account_pubname_starts_with failed" . to_string ()) ;
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name failed".to_string()
            });
            self
        }

        pub fn name_contains<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name_contains = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name_contains failed".to_string()
            });
            self
        }

        pub fn name_ends_with<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name_ends_with = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name_ends_with failed".to_string()
            });
            self
        }

        pub fn name_starts_with<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name_starts_with = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name_starts_with failed".to_string()
            });
            self
        }

        pub fn page_size<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.page_size = value
                .try_into()
                .map_err(|_| "conversion to `i64` for page_size failed".to_string());
            self
        }

        pub fn page_token<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.page_token = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for page_token failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/organizations/{organization_id}/accounts`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                organization_id,
                account_pubname,
                account_pubname_contains,
                account_pubname_ends_with,
                account_pubname_starts_with,
                name,
                name_contains,
                name_ends_with,
                name_starts_with,
                page_size,
                page_token,
            } = self;
            let organization_id = organization_id.map_err(Error::InvalidRequest)?;
            let account_pubname = account_pubname.map_err(Error::InvalidRequest)?;
            let account_pubname_contains =
                account_pubname_contains.map_err(Error::InvalidRequest)?;
            let account_pubname_ends_with =
                account_pubname_ends_with.map_err(Error::InvalidRequest)?;
            let account_pubname_starts_with =
                account_pubname_starts_with.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let name_contains = name_contains.map_err(Error::InvalidRequest)?;
            let name_ends_with = name_ends_with.map_err(Error::InvalidRequest)?;
            let name_starts_with = name_starts_with.map_err(Error::InvalidRequest)?;
            let page_size = page_size.map_err(Error::InvalidRequest)?;
            let page_token = page_token.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/organizations/{}/accounts",
                client.baseurl,
                encode_path(&organization_id.to_string()),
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
                    "account_pubname",
                    &account_pubname,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "account_pubname.contains",
                    &account_pubname_contains,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "account_pubname.endsWith",
                    &account_pubname_ends_with,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "account_pubname.startsWith",
                    &account_pubname_starts_with,
                ))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new(
                    "name.contains",
                    &name_contains,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "name.endsWith",
                    &name_ends_with,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "name.startsWith",
                    &name_starts_with,
                ))
                .query(&progenitor_client::QueryParam::new("page_size", &page_size))
                .query(&progenitor_client::QueryParam::new(
                    "page_token",
                    &page_token,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "organizations_get_accounts",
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
