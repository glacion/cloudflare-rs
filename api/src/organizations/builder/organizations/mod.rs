use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::organization_list_organizations`]
    ///
    ///[`Client::organization_list_organizations`]: crate::Client::organization_list_organizations
    #[derive(Debug, Clone)]
    pub struct OrganizationListOrganizations<'a> {
        client: &'a crate::Client,
        containing_account: Result<::std::string::String, String>,
        containing_organization: Result<::std::string::String, String>,
        containing_user: Result<::std::string::String, String>,
        id: Result<::std::vec::Vec<types::OrganizationsApiOrganizationId>, String>,
        name: Result<::std::string::String, String>,
        name_contains: Result<::std::string::String, String>,
        name_ends_with: Result<::std::string::String, String>,
        name_starts_with: Result<::std::string::String, String>,
        page_size: Result<i64, String>,
        page_token: Result<::std::string::String, String>,
        parent_id: Result<::std::string::String, String>,
    }
    impl<'a> OrganizationListOrganizations<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                containing_account: Err("containing_account was not initialized".to_string()),
                containing_organization: Err(
                    "containing_organization was not initialized".to_string()
                ),
                containing_user: Err("containing_user was not initialized".to_string()),
                id: Err("id was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                name_contains: Err("name_contains was not initialized".to_string()),
                name_ends_with: Err("name_ends_with was not initialized".to_string()),
                name_starts_with: Err("name_starts_with was not initialized".to_string()),
                page_size: Err("page_size was not initialized".to_string()),
                page_token: Err("page_token was not initialized".to_string()),
                parent_id: Err("parent_id was not initialized".to_string()),
            }
        }

        pub fn containing_account<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.containing_account = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for containing_account failed"
                    .to_string()
            });
            self
        }

        pub fn containing_organization<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.containing_organization = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for containing_organization failed"
                    .to_string()
            });
            self
        }

        pub fn containing_user<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.containing_user = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for containing_user failed".to_string()
            });
            self
        }

        pub fn id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::OrganizationsApiOrganizationId>>,
        {
            self . id = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < OrganizationsApiOrganizationId >` for id failed" . to_string ()) ;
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

        pub fn parent_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.parent_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for parent_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/organizations`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                containing_account,
                containing_organization,
                containing_user,
                id,
                name,
                name_contains,
                name_ends_with,
                name_starts_with,
                page_size,
                page_token,
                parent_id,
            } = self;
            let containing_account = containing_account.map_err(Error::InvalidRequest)?;
            let containing_organization = containing_organization.map_err(Error::InvalidRequest)?;
            let containing_user = containing_user.map_err(Error::InvalidRequest)?;
            let id = id.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let name_contains = name_contains.map_err(Error::InvalidRequest)?;
            let name_ends_with = name_ends_with.map_err(Error::InvalidRequest)?;
            let name_starts_with = name_starts_with.map_err(Error::InvalidRequest)?;
            let page_size = page_size.map_err(Error::InvalidRequest)?;
            let page_token = page_token.map_err(Error::InvalidRequest)?;
            let parent_id = parent_id.map_err(Error::InvalidRequest)?;
            let url = format!("{}/organizations", client.baseurl,);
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
                    "containing.account",
                    &containing_account,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "containing.organization",
                    &containing_organization,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "containing.user",
                    &containing_user,
                ))
                .query(&progenitor_client::QueryParam::new("id", &id))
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
                .query(&progenitor_client::QueryParam::new("parent.id", &parent_id))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "organization_list_organizations",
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

    ///Builder for [`Client::organizations_create_user_organization`]
    ///
    ///[`Client::organizations_create_user_organization`]: crate::Client::organizations_create_user_organization
    #[derive(Debug, Clone)]
    pub struct OrganizationsCreateUserOrganization<'a> {
        client: &'a crate::Client,
        body: Result<types::builder::OrganizationsApiOrganization, String>,
    }
    impl<'a> OrganizationsCreateUserOrganization<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::OrganizationsApiOrganization>,
            <V as std::convert::TryInto<types::OrganizationsApiOrganization>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `OrganizationsApiOrganization` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::OrganizationsApiOrganization,
            ) -> types::builder::OrganizationsApiOrganization,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/organizations`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, body } = self;
            let body = body
                .and_then(|v| {
                    types::OrganizationsApiOrganization::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/organizations", client.baseurl,);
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
                operation_id: "organizations_create_user_organization",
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
