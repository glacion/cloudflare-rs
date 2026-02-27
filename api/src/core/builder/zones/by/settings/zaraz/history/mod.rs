use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_zones_zone_identifier_zaraz_history`]
    ///
    ///[`Client::get_zones_zone_identifier_zaraz_history`]: crate::Client::get_zones_zone_identifier_zaraz_history
    #[derive(Debug, Clone)]
    pub struct GetZonesZoneIdentifierZarazHistory<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZarazIdentifier, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        offset: Result<u64, String>,
        sort_field: Result<types::GetZonesZoneIdentifierZarazHistorySortField, String>,
        sort_order: Result<types::GetZonesZoneIdentifierZarazHistorySortOrder, String>,
    }
    impl<'a> GetZonesZoneIdentifierZarazHistory<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                offset: Err("offset was not initialized".to_string()),
                sort_field: Err("sort_field was not initialized".to_string()),
                sort_order: Err("sort_order was not initialized".to_string()),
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

        pub fn limit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::num::NonZeroU64>,
        {
            self.limit = value.try_into().map_err(|_| {
                "conversion to `:: std :: num :: NonZeroU64` for limit failed".to_string()
            });
            self
        }

        pub fn offset<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<u64>,
        {
            self.offset = value
                .try_into()
                .map_err(|_| "conversion to `u64` for offset failed".to_string());
            self
        }

        pub fn sort_field<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetZonesZoneIdentifierZarazHistorySortField>,
        {
            self . sort_field = value . try_into () . map_err (| _ | "conversion to `GetZonesZoneIdentifierZarazHistorySortField` for sort_field failed" . to_string ()) ;
            self
        }

        pub fn sort_order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetZonesZoneIdentifierZarazHistorySortOrder>,
        {
            self . sort_order = value . try_into () . map_err (| _ | "conversion to `GetZonesZoneIdentifierZarazHistorySortOrder` for sort_order failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/settings/zaraz/history`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                limit,
                offset,
                sort_field,
                sort_order,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let offset = offset.map_err(Error::InvalidRequest)?;
            let sort_field = sort_field.map_err(Error::InvalidRequest)?;
            let sort_order = sort_order.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/settings/zaraz/history",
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
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("offset", &offset))
                .query(&progenitor_client::QueryParam::new(
                    "sortField",
                    &sort_field,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "sortOrder",
                    &sort_order,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_zones_zone_identifier_zaraz_history",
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

    ///Builder for [`Client::put_zones_zone_identifier_zaraz_history`]
    ///
    ///[`Client::put_zones_zone_identifier_zaraz_history`]: crate::Client::put_zones_zone_identifier_zaraz_history
    #[derive(Debug, Clone)]
    pub struct PutZonesZoneIdentifierZarazHistory<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZarazIdentifier, String>,
        body: Result<::std::num::NonZeroU64, String>,
    }
    impl<'a> PutZonesZoneIdentifierZarazHistory<'a> {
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
            V: std::convert::TryInto<::std::num::NonZeroU64>,
        {
            self.body = value.try_into().map_err(|_| {
                "conversion to `:: std :: num :: NonZeroU64` for body failed".to_string()
            });
            self
        }

        ///Sends a `PUT` request to `/zones/{zone_id}/settings/zaraz/history`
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
                "{}/zones/{}/settings/zaraz/history",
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
                operation_id: "put_zones_zone_identifier_zaraz_history",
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
