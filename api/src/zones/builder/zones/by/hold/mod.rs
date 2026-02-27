use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::zones_0_hold_get`]
    ///
    ///[`Client::zones_0_hold_get`]: crate::Client::zones_0_hold_get
    #[derive(Debug, Clone)]
    pub struct Zones0HoldGet<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZonesSchemasIdentifier, String>,
    }
    impl<'a> Zones0HoldGet<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesSchemasIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `ZonesSchemasIdentifier` for zone_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/hold`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, zone_id } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/hold",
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
                operation_id: "zones_0_hold_get",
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

    ///Builder for [`Client::zones_0_hold_post`]
    ///
    ///[`Client::zones_0_hold_post`]: crate::Client::zones_0_hold_post
    #[derive(Debug, Clone)]
    pub struct Zones0HoldPost<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZonesSchemasIdentifier, String>,
        include_subdomains: Result<bool, String>,
    }
    impl<'a> Zones0HoldPost<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                include_subdomains: Err("include_subdomains was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesSchemasIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `ZonesSchemasIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn include_subdomains<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.include_subdomains = value
                .try_into()
                .map_err(|_| "conversion to `bool` for include_subdomains failed".to_string());
            self
        }

        ///Sends a `POST` request to `/zones/{zone_id}/hold`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                include_subdomains,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let include_subdomains = include_subdomains.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/hold",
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
                .query(&progenitor_client::QueryParam::new(
                    "include_subdomains",
                    &include_subdomains,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "zones_0_hold_post",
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

    ///Builder for [`Client::zones_0_hold_delete`]
    ///
    ///[`Client::zones_0_hold_delete`]: crate::Client::zones_0_hold_delete
    #[derive(Debug, Clone)]
    pub struct Zones0HoldDelete<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZonesSchemasIdentifier, String>,
        hold_after: Result<::std::string::String, String>,
    }
    impl<'a> Zones0HoldDelete<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                hold_after: Err("hold_after was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesSchemasIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `ZonesSchemasIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn hold_after<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.hold_after = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for hold_after failed".to_string()
            });
            self
        }

        ///Sends a `DELETE` request to `/zones/{zone_id}/hold`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                hold_after,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let hold_after = hold_after.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/hold",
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
                .delete(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .query(&progenitor_client::QueryParam::new(
                    "hold_after",
                    &hold_after,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "zones_0_hold_delete",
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

    ///Builder for [`Client::zones_0_hold_patch`]
    ///
    ///[`Client::zones_0_hold_patch`]: crate::Client::zones_0_hold_patch
    #[derive(Debug, Clone)]
    pub struct Zones0HoldPatch<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZonesSchemasIdentifier, String>,
        body: Result<types::builder::Zones0HoldPatchBody, String>,
    }
    impl<'a> Zones0HoldPatch<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesSchemasIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `ZonesSchemasIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::Zones0HoldPatchBody>,
            <V as std::convert::TryInto<types::Zones0HoldPatchBody>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `Zones0HoldPatchBody` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::Zones0HoldPatchBody,
            ) -> types::builder::Zones0HoldPatchBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to `/zones/{zone_id}/hold`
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
                .and_then(|v| types::Zones0HoldPatchBody::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/hold",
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
                .patch(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "zones_0_hold_patch",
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
