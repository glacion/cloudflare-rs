use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::zone_cache_settings_get_variants_setting`]
    ///
    ///[`Client::zone_cache_settings_get_variants_setting`]: crate::Client::zone_cache_settings_get_variants_setting
    #[derive(Debug, Clone)]
    pub struct ZoneCacheSettingsGetVariantsSetting<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::CacheRulesIdentifier, String>,
    }
    impl<'a> ZoneCacheSettingsGetVariantsSetting<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CacheRulesIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `CacheRulesIdentifier` for zone_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/cache/variants`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, zone_id } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/cache/variants",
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
                operation_id: "zone_cache_settings_get_variants_setting",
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

    ///Builder for [`Client::zone_cache_settings_delete_variants_setting`]
    ///
    ///[`Client::zone_cache_settings_delete_variants_setting`]: crate::Client::zone_cache_settings_delete_variants_setting
    #[derive(Debug, Clone)]
    pub struct ZoneCacheSettingsDeleteVariantsSetting<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::CacheRulesIdentifier, String>,
    }
    impl<'a> ZoneCacheSettingsDeleteVariantsSetting<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CacheRulesIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `CacheRulesIdentifier` for zone_id failed".to_string());
            self
        }

        ///Sends a `DELETE` request to `/zones/{zone_id}/cache/variants`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, zone_id } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/cache/variants",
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
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "zone_cache_settings_delete_variants_setting",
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

    ///Builder for [`Client::zone_cache_settings_change_variants_setting`]
    ///
    ///[`Client::zone_cache_settings_change_variants_setting`]: crate::Client::zone_cache_settings_change_variants_setting
    #[derive(Debug, Clone)]
    pub struct ZoneCacheSettingsChangeVariantsSetting<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::CacheRulesIdentifier, String>,
        body: Result<types::builder::ZoneCacheSettingsChangeVariantsSettingBody, String>,
    }
    impl<'a> ZoneCacheSettingsChangeVariantsSetting<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CacheRulesIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `CacheRulesIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZoneCacheSettingsChangeVariantsSettingBody>,
            <V as std::convert::TryInto<types::ZoneCacheSettingsChangeVariantsSettingBody>>::Error:
                std::fmt::Display,
        {
            self . body = value . try_into () . map (From :: from) . map_err (| s | format ! ("conversion to `ZoneCacheSettingsChangeVariantsSettingBody` for body failed: {}" , s)) ;
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::ZoneCacheSettingsChangeVariantsSettingBody,
            )
                -> types::builder::ZoneCacheSettingsChangeVariantsSettingBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to `/zones/{zone_id}/cache/variants`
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
                    types::ZoneCacheSettingsChangeVariantsSettingBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/cache/variants",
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
                operation_id: "zone_cache_settings_change_variants_setting",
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
