use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::zone_settings_get_all_zone_settings`]
    ///
    ///[`Client::zone_settings_get_all_zone_settings`]: crate::Client::zone_settings_get_all_zone_settings
    #[derive(Debug, Clone)]
    pub struct ZoneSettingsGetAllZoneSettings<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZonesIdentifier, String>,
    }
    impl<'a> ZoneSettingsGetAllZoneSettings<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `ZonesIdentifier` for zone_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/settings`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, zone_id } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/settings",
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
                operation_id: "zone_settings_get_all_zone_settings",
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

    ///Builder for [`Client::zone_settings_edit_zone_settings_info`]
    ///
    ///[`Client::zone_settings_edit_zone_settings_info`]: crate::Client::zone_settings_edit_zone_settings_info
    #[derive(Debug, Clone)]
    pub struct ZoneSettingsEditZoneSettingsInfo<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZonesIdentifier, String>,
        body: Result<types::ZonesMultipleSettings, String>,
    }
    impl<'a> ZoneSettingsEditZoneSettingsInfo<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `ZonesIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesMultipleSettings>,
        {
            self.body = value
                .try_into()
                .map_err(|_| "conversion to `ZonesMultipleSettings` for body failed".to_string());
            self
        }

        ///Sends a `PATCH` request to `/zones/{zone_id}/settings`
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
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/settings",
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
                operation_id: "zone_settings_edit_zone_settings_info",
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

mod aegis;
mod by;
mod fonts;
mod speed_brain;

pub use aegis::*;
pub use by::*;
pub use fonts::*;
pub use speed_brain::*;
