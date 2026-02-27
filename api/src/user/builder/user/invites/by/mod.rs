use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::user_s_invites_invitation_details`]
    ///
    ///[`Client::user_s_invites_invitation_details`]: crate::Client::user_s_invites_invitation_details
    #[derive(Debug, Clone)]
    pub struct UserSInvitesInvitationDetails<'a> {
        client: &'a crate::Client,
        invite_id: Result<types::IamInviteComponentsSchemasIdentifier, String>,
    }
    impl<'a> UserSInvitesInvitationDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                invite_id: Err("invite_id was not initialized".to_string()),
            }
        }

        pub fn invite_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::IamInviteComponentsSchemasIdentifier>,
        {
            self.invite_id = value.try_into().map_err(|_| {
                "conversion to `IamInviteComponentsSchemasIdentifier` for invite_id failed"
                    .to_string()
            });
            self
        }

        ///Sends a `GET` request to `/user/invites/{invite_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, invite_id } = self;
            let invite_id = invite_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/invites/{}",
                client.baseurl,
                encode_path(&invite_id.to_string()),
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
                operation_id: "user_s_invites_invitation_details",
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

    ///Builder for [`Client::user_s_invites_respond_to_invitation`]
    ///
    ///[`Client::user_s_invites_respond_to_invitation`]: crate::Client::user_s_invites_respond_to_invitation
    #[derive(Debug, Clone)]
    pub struct UserSInvitesRespondToInvitation<'a> {
        client: &'a crate::Client,
        invite_id: Result<types::IamInviteComponentsSchemasIdentifier, String>,
        body: Result<types::builder::UserSInvitesRespondToInvitationBody, String>,
    }
    impl<'a> UserSInvitesRespondToInvitation<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                invite_id: Err("invite_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn invite_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::IamInviteComponentsSchemasIdentifier>,
        {
            self.invite_id = value.try_into().map_err(|_| {
                "conversion to `IamInviteComponentsSchemasIdentifier` for invite_id failed"
                    .to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::UserSInvitesRespondToInvitationBody>,
            <V as std::convert::TryInto<types::UserSInvitesRespondToInvitationBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `UserSInvitesRespondToInvitationBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::UserSInvitesRespondToInvitationBody,
            ) -> types::builder::UserSInvitesRespondToInvitationBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to `/user/invites/{invite_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                invite_id,
                body,
            } = self;
            let invite_id = invite_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::UserSInvitesRespondToInvitationBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/user/invites/{}",
                client.baseurl,
                encode_path(&invite_id.to_string()),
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
                operation_id: "user_s_invites_respond_to_invitation",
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
