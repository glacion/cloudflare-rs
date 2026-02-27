use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::zone_level_access_groups_list_access_groups`]
    ///
    ///[`Client::zone_level_access_groups_list_access_groups`]: crate::Client::zone_level_access_groups_list_access_groups
    #[derive(Debug, Clone)]
    pub struct ZoneLevelAccessGroupsListAccessGroups<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::AccessIdentifier, String>,
    }
    impl<'a> ZoneLevelAccessGroupsListAccessGroups<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::AccessIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `AccessIdentifier` for zone_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/access/groups`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, zone_id } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/access/groups",
                client.baseurl,
                encode_path(&zone_id.to_string()),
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
                operation_id: "zone_level_access_groups_list_access_groups",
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

    ///Builder for [`Client::zone_level_access_groups_create_an_access_group`]
    ///
    ///[`Client::zone_level_access_groups_create_an_access_group`]: crate::Client::zone_level_access_groups_create_an_access_group
    #[derive(Debug, Clone)]
    pub struct ZoneLevelAccessGroupsCreateAnAccessGroup<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::AccessIdentifier, String>,
        body: Result<types::builder::ZoneLevelAccessGroupsCreateAnAccessGroupBody, String>,
    }
    impl<'a> ZoneLevelAccessGroupsCreateAnAccessGroup<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::AccessIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `AccessIdentifier` for zone_id failed".to_string());
            self
        }        pub fn body < V > (mut self , value : V) -> Self where V : std :: convert :: TryInto < types :: ZoneLevelAccessGroupsCreateAnAccessGroupBody > , < V as std :: convert :: TryInto < types :: ZoneLevelAccessGroupsCreateAnAccessGroupBody >> :: Error : std :: fmt :: Display ,{
            self . body = value . try_into () . map (From :: from) . map_err (| s | format ! ("conversion to `ZoneLevelAccessGroupsCreateAnAccessGroupBody` for body failed: {}" , s)) ;
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::ZoneLevelAccessGroupsCreateAnAccessGroupBody,
            )
                -> types::builder::ZoneLevelAccessGroupsCreateAnAccessGroupBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/zones/{zone_id}/access/groups`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::ZoneLevelAccessGroupsCreateAnAccessGroupBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/access/groups",
                client.baseurl,
                encode_path(&zone_id.to_string()),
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
                operation_id: "zone_level_access_groups_create_an_access_group",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                201u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }

mod by;

pub use by::*;
