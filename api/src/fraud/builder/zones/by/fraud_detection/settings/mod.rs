use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::fraud_detection_zone_get_settings`]
    ///
    ///[`Client::fraud_detection_zone_get_settings`]: crate::Client::fraud_detection_zone_get_settings
    #[derive(Debug, Clone)]
    pub struct FraudDetectionZoneGetSettings<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FraudIdentifier, String>,
    }
    impl<'a> FraudDetectionZoneGetSettings<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FraudIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `FraudIdentifier` for zone_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/fraud_detection/settings`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, zone_id } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/fraud_detection/settings",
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
                operation_id: "fraud_detection_zone_get_settings",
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

    ///Builder for [`Client::fraud_detection_zone_update_settings`]
    ///
    ///[`Client::fraud_detection_zone_update_settings`]: crate::Client::fraud_detection_zone_update_settings
    #[derive(Debug, Clone)]
    pub struct FraudDetectionZoneUpdateSettings<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FraudIdentifier, String>,
        body: Result<types::builder::FraudFraudSettings, String>,
    }
    impl<'a> FraudDetectionZoneUpdateSettings<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FraudIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `FraudIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FraudFraudSettings>,
            <V as std::convert::TryInto<types::FraudFraudSettings>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `FraudFraudSettings` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::FraudFraudSettings,
            ) -> types::builder::FraudFraudSettings,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/zones/{zone_id}/fraud_detection/settings`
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
                .and_then(|v| types::FraudFraudSettings::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/fraud_detection/settings",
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
                .put(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "fraud_detection_zone_update_settings",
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
