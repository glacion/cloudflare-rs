use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::members_list`]
    ///
    ///[`Client::members_list`]: crate::Client::members_list
    #[derive(Debug, Clone)]
    pub struct MembersList<'a> {
        client: &'a crate::Client,
        organization_id: Result<types::OrganizationsApiOrganizationId, String>,
        page_size: Result<i64, String>,
        page_token: Result<::std::string::String, String>,
        status: Result<::std::vec::Vec<types::MembersListStatusItem>, String>,
        user_email: Result<::std::string::String, String>,
        user_email_contains: Result<::std::string::String, String>,
        user_email_ends_with: Result<::std::string::String, String>,
        user_email_starts_with: Result<::std::string::String, String>,
    }
    impl<'a> MembersList<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                organization_id: Err("organization_id was not initialized".to_string()),
                page_size: Err("page_size was not initialized".to_string()),
                page_token: Err("page_token was not initialized".to_string()),
                status: Err("status was not initialized".to_string()),
                user_email: Err("user_email was not initialized".to_string()),
                user_email_contains: Err("user_email_contains was not initialized".to_string()),
                user_email_ends_with: Err("user_email_ends_with was not initialized".to_string()),
                user_email_starts_with: Err(
                    "user_email_starts_with was not initialized".to_string()
                ),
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

        pub fn status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::MembersListStatusItem>>,
        {
            self . status = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < MembersListStatusItem >` for status failed" . to_string ()) ;
            self
        }

        pub fn user_email<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.user_email = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for user_email failed".to_string()
            });
            self
        }

        pub fn user_email_contains<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.user_email_contains = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for user_email_contains failed"
                    .to_string()
            });
            self
        }

        pub fn user_email_ends_with<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.user_email_ends_with = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for user_email_ends_with failed"
                    .to_string()
            });
            self
        }

        pub fn user_email_starts_with<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.user_email_starts_with = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for user_email_starts_with failed"
                    .to_string()
            });
            self
        }

        ///Sends a `GET` request to `/organizations/{organization_id}/members`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                organization_id,
                page_size,
                page_token,
                status,
                user_email,
                user_email_contains,
                user_email_ends_with,
                user_email_starts_with,
            } = self;
            let organization_id = organization_id.map_err(Error::InvalidRequest)?;
            let page_size = page_size.map_err(Error::InvalidRequest)?;
            let page_token = page_token.map_err(Error::InvalidRequest)?;
            let status = status.map_err(Error::InvalidRequest)?;
            let user_email = user_email.map_err(Error::InvalidRequest)?;
            let user_email_contains = user_email_contains.map_err(Error::InvalidRequest)?;
            let user_email_ends_with = user_email_ends_with.map_err(Error::InvalidRequest)?;
            let user_email_starts_with = user_email_starts_with.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/organizations/{}/members",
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
                .query(&progenitor_client::QueryParam::new("page_size", &page_size))
                .query(&progenitor_client::QueryParam::new(
                    "page_token",
                    &page_token,
                ))
                .query(&progenitor_client::QueryParam::new("status", &status))
                .query(&progenitor_client::QueryParam::new(
                    "user.email",
                    &user_email,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "user.email.contains",
                    &user_email_contains,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "user.email.endsWith",
                    &user_email_ends_with,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "user.email.startsWith",
                    &user_email_starts_with,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "members_list",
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

    ///Builder for [`Client::members_create`]
    ///
    ///[`Client::members_create`]: crate::Client::members_create
    #[derive(Debug, Clone)]
    pub struct MembersCreate<'a> {
        client: &'a crate::Client,
        organization_id: Result<types::OrganizationsApiOrganizationId, String>,
        body: Result<types::builder::OrganizationsApiCreateMemberRequest, String>,
    }
    impl<'a> MembersCreate<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                organization_id: Err("organization_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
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

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::OrganizationsApiCreateMemberRequest>,
            <V as std::convert::TryInto<types::OrganizationsApiCreateMemberRequest>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `OrganizationsApiCreateMemberRequest` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::OrganizationsApiCreateMemberRequest,
            ) -> types::builder::OrganizationsApiCreateMemberRequest,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/organizations/{organization_id}/members`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                organization_id,
                body,
            } = self;
            let organization_id = organization_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::OrganizationsApiCreateMemberRequest::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/organizations/{}/members",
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
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "members_create",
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
