use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::zone_settings_get_single_setting`]
    ///
    ///[`Client::zone_settings_get_single_setting`]: crate::Client::zone_settings_get_single_setting
    #[derive(Debug, Clone)]
    pub struct ZoneSettingsGetSingleSetting<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZonesIdentifier, String>,
        setting_id: Result<types::ZonesSettingName, String>,
    }
    impl<'a> ZoneSettingsGetSingleSetting<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                setting_id: Err("setting_id was not initialized".to_string()),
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

        pub fn setting_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesSettingName>,
        {
            self.setting_id = value
                .try_into()
                .map_err(|_| "conversion to `ZonesSettingName` for setting_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/settings/{setting_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                setting_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let setting_id = setting_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/settings/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&setting_id.to_string()),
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
                operation_id: "zone_settings_get_single_setting",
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

    ///Builder for [`Client::zone_settings_edit_single_setting`]
    ///
    ///[`Client::zone_settings_edit_single_setting`]: crate::Client::zone_settings_edit_single_setting
    #[derive(Debug, Clone)]
    pub struct ZoneSettingsEditSingleSetting<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZonesIdentifier, String>,
        setting_id: Result<types::ZonesSettingName, String>,
        body: Result<types::builder::ZonesZoneSettingsSingleRequestSchema, String>,
    }
    impl<'a> ZoneSettingsEditSingleSetting<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                setting_id: Err("setting_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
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

        pub fn setting_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesSettingName>,
        {
            self.setting_id = value
                .try_into()
                .map_err(|_| "conversion to `ZonesSettingName` for setting_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesZoneSettingsSingleRequestSchema>,
            <V as std::convert::TryInto<types::ZonesZoneSettingsSingleRequestSchema>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `ZonesZoneSettingsSingleRequestSchema` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::ZonesZoneSettingsSingleRequestSchema,
            )
                -> types::builder::ZonesZoneSettingsSingleRequestSchema,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to `/zones/{zone_id}/settings/{setting_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                setting_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let setting_id = setting_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::ZonesZoneSettingsSingleRequestSchema::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/settings/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&setting_id.to_string()),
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
                operation_id: "zone_settings_edit_single_setting",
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
