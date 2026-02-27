use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::magic_gre_tunnels_list_gre_tunnels`]
    ///
    ///[`Client::magic_gre_tunnels_list_gre_tunnels`]: crate::Client::magic_gre_tunnels_list_gre_tunnels
    #[derive(Debug, Clone)]
    pub struct MagicGreTunnelsListGreTunnels<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicIdentifier, String>,
        x_magic_new_hc_target: Result<bool, String>,
    }
    impl<'a> MagicGreTunnelsListGreTunnels<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                x_magic_new_hc_target: Err("x_magic_new_hc_target was not initialized".to_string()),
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

        pub fn x_magic_new_hc_target<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.x_magic_new_hc_target = value
                .try_into()
                .map_err(|_| "conversion to `bool` for x_magic_new_hc_target failed".to_string());
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/magic/gre_tunnels`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                x_magic_new_hc_target,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let x_magic_new_hc_target = x_magic_new_hc_target.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/magic/gre_tunnels",
                client.baseurl,
                encode_path(&account_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            header_map.append(
                "x-magic-new-hc-target",
                x_magic_new_hc_target.to_string().try_into()?,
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
                operation_id: "magic_gre_tunnels_list_gre_tunnels",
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

    ///Builder for [`Client::magic_gre_tunnels_update_multiple_gre_tunnels`]
    ///
    ///[`Client::magic_gre_tunnels_update_multiple_gre_tunnels`]: crate::Client::magic_gre_tunnels_update_multiple_gre_tunnels
    #[derive(Debug, Clone)]
    pub struct MagicGreTunnelsUpdateMultipleGreTunnels<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicIdentifier, String>,
        x_magic_new_hc_target: Result<bool, String>,
        body: Result<types::builder::MagicGreTunnelsUpdateMultipleGreTunnelsBody, String>,
    }
    impl<'a> MagicGreTunnelsUpdateMultipleGreTunnels<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                x_magic_new_hc_target: Err("x_magic_new_hc_target was not initialized".to_string()),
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

        pub fn x_magic_new_hc_target<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.x_magic_new_hc_target = value
                .try_into()
                .map_err(|_| "conversion to `bool` for x_magic_new_hc_target failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicGreTunnelsUpdateMultipleGreTunnelsBody>,
            <V as std::convert::TryInto<types::MagicGreTunnelsUpdateMultipleGreTunnelsBody>>::Error:
                std::fmt::Display,
        {
            self . body = value . try_into () . map (From :: from) . map_err (| s | format ! ("conversion to `MagicGreTunnelsUpdateMultipleGreTunnelsBody` for body failed: {}" , s)) ;
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::MagicGreTunnelsUpdateMultipleGreTunnelsBody,
            )
                -> types::builder::MagicGreTunnelsUpdateMultipleGreTunnelsBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/accounts/{account_id}/magic/gre_tunnels`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                x_magic_new_hc_target,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let x_magic_new_hc_target = x_magic_new_hc_target.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::MagicGreTunnelsUpdateMultipleGreTunnelsBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/magic/gre_tunnels",
                client.baseurl,
                encode_path(&account_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            header_map.append(
                "x-magic-new-hc-target",
                x_magic_new_hc_target.to_string().try_into()?,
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
                operation_id: "magic_gre_tunnels_update_multiple_gre_tunnels",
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

    ///Builder for [`Client::magic_gre_tunnels_create_gre_tunnels`]
    ///
    ///[`Client::magic_gre_tunnels_create_gre_tunnels`]: crate::Client::magic_gre_tunnels_create_gre_tunnels
    #[derive(Debug, Clone)]
    pub struct MagicGreTunnelsCreateGreTunnels<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicIdentifier, String>,
        x_magic_new_hc_target: Result<bool, String>,
        body: Result<types::builder::MagicCreateGreTunnelRequest, String>,
    }
    impl<'a> MagicGreTunnelsCreateGreTunnels<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                x_magic_new_hc_target: Err("x_magic_new_hc_target was not initialized".to_string()),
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

        pub fn x_magic_new_hc_target<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.x_magic_new_hc_target = value
                .try_into()
                .map_err(|_| "conversion to `bool` for x_magic_new_hc_target failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicCreateGreTunnelRequest>,
            <V as std::convert::TryInto<types::MagicCreateGreTunnelRequest>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `MagicCreateGreTunnelRequest` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::MagicCreateGreTunnelRequest,
            ) -> types::builder::MagicCreateGreTunnelRequest,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/magic/gre_tunnels`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                x_magic_new_hc_target,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let x_magic_new_hc_target = x_magic_new_hc_target.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::MagicCreateGreTunnelRequest::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/magic/gre_tunnels",
                client.baseurl,
                encode_path(&account_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            header_map.append(
                "x-magic-new-hc-target",
                x_magic_new_hc_target.to_string().try_into()?,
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
                operation_id: "magic_gre_tunnels_create_gre_tunnels",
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
