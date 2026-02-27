use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::filters_get_a_filter`]
    ///
    ///[`Client::filters_get_a_filter`]: crate::Client::filters_get_a_filter
    #[derive(Debug, Clone)]
    pub struct FiltersGetAFilter<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FirewallIdentifier, String>,
        filter_id: Result<types::FirewallFiltersComponentsSchemasId, String>,
    }
    impl<'a> FiltersGetAFilter<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                filter_id: Err("filter_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `FirewallIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn filter_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallFiltersComponentsSchemasId>,
        {
            self.filter_id = value.try_into().map_err(|_| {
                "conversion to `FirewallFiltersComponentsSchemasId` for filter_id failed"
                    .to_string()
            });
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/filters/{filter_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                filter_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let filter_id = filter_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/filters/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&filter_id.to_string()),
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
                operation_id: "filters_get_a_filter",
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

    ///Builder for [`Client::filters_update_a_filter`]
    ///
    ///[`Client::filters_update_a_filter`]: crate::Client::filters_update_a_filter
    #[derive(Debug, Clone)]
    pub struct FiltersUpdateAFilter<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FirewallIdentifier, String>,
        filter_id: Result<types::FirewallFiltersComponentsSchemasId, String>,
        body: Result<types::builder::FirewallFilter, String>,
    }
    impl<'a> FiltersUpdateAFilter<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                filter_id: Err("filter_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `FirewallIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn filter_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallFiltersComponentsSchemasId>,
        {
            self.filter_id = value.try_into().map_err(|_| {
                "conversion to `FirewallFiltersComponentsSchemasId` for filter_id failed"
                    .to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallFilter>,
            <V as std::convert::TryInto<types::FirewallFilter>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `FirewallFilter` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(types::builder::FirewallFilter) -> types::builder::FirewallFilter,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/zones/{zone_id}/filters/{filter_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                filter_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let filter_id = filter_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::FirewallFilter::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/filters/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&filter_id.to_string()),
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
                operation_id: "filters_update_a_filter",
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

    ///Builder for [`Client::filters_delete_a_filter`]
    ///
    ///[`Client::filters_delete_a_filter`]: crate::Client::filters_delete_a_filter
    #[derive(Debug, Clone)]
    pub struct FiltersDeleteAFilter<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FirewallIdentifier, String>,
        filter_id: Result<types::FirewallFiltersComponentsSchemasId, String>,
    }
    impl<'a> FiltersDeleteAFilter<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                filter_id: Err("filter_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `FirewallIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn filter_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallFiltersComponentsSchemasId>,
        {
            self.filter_id = value.try_into().map_err(|_| {
                "conversion to `FirewallFiltersComponentsSchemasId` for filter_id failed"
                    .to_string()
            });
            self
        }

        ///Sends a `DELETE` request to `/zones/{zone_id}/filters/{filter_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                filter_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let filter_id = filter_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/filters/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&filter_id.to_string()),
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
                operation_id: "filters_delete_a_filter",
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
