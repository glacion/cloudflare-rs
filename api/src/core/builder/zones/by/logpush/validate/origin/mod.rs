use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::post_zones_zone_id_logpush_validate_origin`]
    ///
    ///[`Client::post_zones_zone_id_logpush_validate_origin`]: crate::Client::post_zones_zone_id_logpush_validate_origin
    #[derive(Debug, Clone)]
    pub struct PostZonesZoneIdLogpushValidateOrigin<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::LogpushIdentifier, String>,
        body: Result<types::builder::PostZonesZoneIdLogpushValidateOriginBody, String>,
    }
    impl<'a> PostZonesZoneIdLogpushValidateOrigin<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogpushIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `LogpushIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::PostZonesZoneIdLogpushValidateOriginBody>,
            <V as std::convert::TryInto<types::PostZonesZoneIdLogpushValidateOriginBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `PostZonesZoneIdLogpushValidateOriginBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::PostZonesZoneIdLogpushValidateOriginBody,
            )
                -> types::builder::PostZonesZoneIdLogpushValidateOriginBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/zones/{zone_id}/logpush/validate/origin`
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
                    types::PostZonesZoneIdLogpushValidateOriginBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/logpush/validate/origin",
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
                operation_id: "post_zones_zone_id_logpush_validate_origin",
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
