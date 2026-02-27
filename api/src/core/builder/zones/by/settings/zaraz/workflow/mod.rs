use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_zones_zone_identifier_zaraz_workflow`]
    ///
    ///[`Client::get_zones_zone_identifier_zaraz_workflow`]: crate::Client::get_zones_zone_identifier_zaraz_workflow
    #[derive(Debug, Clone)]
    pub struct GetZonesZoneIdentifierZarazWorkflow<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZarazIdentifier, String>,
    }
    impl<'a> GetZonesZoneIdentifierZarazWorkflow<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZarazIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `ZarazIdentifier` for zone_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/settings/zaraz/workflow`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, zone_id } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/settings/zaraz/workflow",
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
                operation_id: "get_zones_zone_identifier_zaraz_workflow",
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

    ///Builder for [`Client::put_zones_zone_identifier_zaraz_workflow`]
    ///
    ///[`Client::put_zones_zone_identifier_zaraz_workflow`]: crate::Client::put_zones_zone_identifier_zaraz_workflow
    #[derive(Debug, Clone)]
    pub struct PutZonesZoneIdentifierZarazWorkflow<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZarazIdentifier, String>,
        body: Result<types::ZarazZarazWorkflow, String>,
    }
    impl<'a> PutZonesZoneIdentifierZarazWorkflow<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZarazIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `ZarazIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZarazZarazWorkflow>,
        {
            self.body = value
                .try_into()
                .map_err(|_| "conversion to `ZarazZarazWorkflow` for body failed".to_string());
            self
        }

        ///Sends a `PUT` request to `/zones/{zone_id}/settings/zaraz/workflow`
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
                "{}/zones/{}/settings/zaraz/workflow",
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
                operation_id: "put_zones_zone_identifier_zaraz_workflow",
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
