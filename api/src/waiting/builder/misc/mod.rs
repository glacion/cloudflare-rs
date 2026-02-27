use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::waiting_room_waiting_room_details`]
    ///
    ///[`Client::waiting_room_waiting_room_details`]: crate::Client::waiting_room_waiting_room_details
    #[derive(Debug, Clone)]
    pub struct WaitingRoomWaitingRoomDetails<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
    }
    impl<'a> WaitingRoomWaitingRoomDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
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
                operation_id: "waiting_room_waiting_room_details",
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

    ///Builder for [`Client::waiting_room_update_waiting_room`]
    ///
    ///[`Client::waiting_room_update_waiting_room`]: crate::Client::waiting_room_update_waiting_room
    #[derive(Debug, Clone)]
    pub struct WaitingRoomUpdateWaitingRoom<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        body: Result<types::builder::WaitingroomQueryWaitingroom, String>,
    }
    impl<'a> WaitingRoomUpdateWaitingRoom<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomQueryWaitingroom>,
            <V as std::convert::TryInto<types::WaitingroomQueryWaitingroom>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `WaitingroomQueryWaitingroom` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::WaitingroomQueryWaitingroom,
            ) -> types::builder::WaitingroomQueryWaitingroom,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::WaitingroomQueryWaitingroom::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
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
                operation_id: "waiting_room_update_waiting_room",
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

    ///Builder for [`Client::waiting_room_delete_waiting_room`]
    ///
    ///[`Client::waiting_room_delete_waiting_room`]: crate::Client::waiting_room_delete_waiting_room
    #[derive(Debug, Clone)]
    pub struct WaitingRoomDeleteWaitingRoom<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> WaitingRoomDeleteWaitingRoom<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: serde_json :: Map < :: std :: string :: String , :: serde_json :: Value >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `DELETE` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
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
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "waiting_room_delete_waiting_room",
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

    ///Builder for [`Client::waiting_room_patch_waiting_room`]
    ///
    ///[`Client::waiting_room_patch_waiting_room`]: crate::Client::waiting_room_patch_waiting_room
    #[derive(Debug, Clone)]
    pub struct WaitingRoomPatchWaitingRoom<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        body: Result<types::builder::WaitingroomQueryWaitingroom, String>,
    }
    impl<'a> WaitingRoomPatchWaitingRoom<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomQueryWaitingroom>,
            <V as std::convert::TryInto<types::WaitingroomQueryWaitingroom>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `WaitingroomQueryWaitingroom` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::WaitingroomQueryWaitingroom,
            ) -> types::builder::WaitingroomQueryWaitingroom,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::WaitingroomQueryWaitingroom::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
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
                operation_id: "waiting_room_patch_waiting_room",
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

    ///Builder for [`Client::waiting_room_list_events`]
    ///
    ///[`Client::waiting_room_list_events`]: crate::Client::waiting_room_list_events
    #[derive(Debug, Clone)]
    pub struct WaitingRoomListEvents<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        page: Result<f64, String>,
        per_page: Result<f64, String>,
    }
    impl<'a> WaitingRoomListEvents<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `f64` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `f64` for per_page failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/events`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                page,
                per_page,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/events",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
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
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "waiting_room_list_events",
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

    ///Builder for [`Client::waiting_room_create_event`]
    ///
    ///[`Client::waiting_room_create_event`]: crate::Client::waiting_room_create_event
    #[derive(Debug, Clone)]
    pub struct WaitingRoomCreateEvent<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        body: Result<types::builder::WaitingroomQueryEvent, String>,
    }
    impl<'a> WaitingRoomCreateEvent<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomQueryEvent>,
            <V as std::convert::TryInto<types::WaitingroomQueryEvent>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `WaitingroomQueryEvent` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::WaitingroomQueryEvent,
            ) -> types::builder::WaitingroomQueryEvent,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/events`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::WaitingroomQueryEvent::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/events",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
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
                operation_id: "waiting_room_create_event",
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

    ///Builder for [`Client::waiting_room_event_details`]
    ///
    ///[`Client::waiting_room_event_details`]: crate::Client::waiting_room_event_details
    #[derive(Debug, Clone)]
    pub struct WaitingRoomEventDetails<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        event_id: Result<types::WaitingroomEventId, String>,
    }
    impl<'a> WaitingRoomEventDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                event_id: Err("event_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn event_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomEventId>,
        {
            self.event_id = value
                .try_into()
                .map_err(|_| "conversion to `WaitingroomEventId` for event_id failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/events/{event_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                event_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let event_id = event_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/events/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
                encode_path(&event_id.to_string()),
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
                operation_id: "waiting_room_event_details",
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

    ///Builder for [`Client::waiting_room_update_event`]
    ///
    ///[`Client::waiting_room_update_event`]: crate::Client::waiting_room_update_event
    #[derive(Debug, Clone)]
    pub struct WaitingRoomUpdateEvent<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        event_id: Result<types::WaitingroomEventId, String>,
        body: Result<types::builder::WaitingroomQueryEvent, String>,
    }
    impl<'a> WaitingRoomUpdateEvent<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                event_id: Err("event_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn event_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomEventId>,
        {
            self.event_id = value
                .try_into()
                .map_err(|_| "conversion to `WaitingroomEventId` for event_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomQueryEvent>,
            <V as std::convert::TryInto<types::WaitingroomQueryEvent>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `WaitingroomQueryEvent` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::WaitingroomQueryEvent,
            ) -> types::builder::WaitingroomQueryEvent,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/events/{event_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                event_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let event_id = event_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::WaitingroomQueryEvent::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/events/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
                encode_path(&event_id.to_string()),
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
                operation_id: "waiting_room_update_event",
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

    ///Builder for [`Client::waiting_room_delete_event`]
    ///
    ///[`Client::waiting_room_delete_event`]: crate::Client::waiting_room_delete_event
    #[derive(Debug, Clone)]
    pub struct WaitingRoomDeleteEvent<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        event_id: Result<types::WaitingroomEventId, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> WaitingRoomDeleteEvent<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                event_id: Err("event_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn event_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomEventId>,
        {
            self.event_id = value
                .try_into()
                .map_err(|_| "conversion to `WaitingroomEventId` for event_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: serde_json :: Map < :: std :: string :: String , :: serde_json :: Value >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `DELETE` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/events/{event_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                event_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let event_id = event_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/events/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
                encode_path(&event_id.to_string()),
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
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "waiting_room_delete_event",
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

    ///Builder for [`Client::waiting_room_patch_event`]
    ///
    ///[`Client::waiting_room_patch_event`]: crate::Client::waiting_room_patch_event
    #[derive(Debug, Clone)]
    pub struct WaitingRoomPatchEvent<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        event_id: Result<types::WaitingroomEventId, String>,
        body: Result<types::builder::WaitingroomQueryEvent, String>,
    }
    impl<'a> WaitingRoomPatchEvent<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                event_id: Err("event_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn event_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomEventId>,
        {
            self.event_id = value
                .try_into()
                .map_err(|_| "conversion to `WaitingroomEventId` for event_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomQueryEvent>,
            <V as std::convert::TryInto<types::WaitingroomQueryEvent>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `WaitingroomQueryEvent` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::WaitingroomQueryEvent,
            ) -> types::builder::WaitingroomQueryEvent,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/events/{event_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                event_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let event_id = event_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::WaitingroomQueryEvent::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/events/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
                encode_path(&event_id.to_string()),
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
                operation_id: "waiting_room_patch_event",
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

    ///Builder for [`Client::waiting_room_preview_active_event_details`]
    ///
    ///[`Client::waiting_room_preview_active_event_details`]: crate::Client::waiting_room_preview_active_event_details
    #[derive(Debug, Clone)]
    pub struct WaitingRoomPreviewActiveEventDetails<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        event_id: Result<types::WaitingroomEventId, String>,
    }
    impl<'a> WaitingRoomPreviewActiveEventDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                event_id: Err("event_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn event_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomEventId>,
        {
            self.event_id = value
                .try_into()
                .map_err(|_| "conversion to `WaitingroomEventId` for event_id failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/events/{event_id}/
        /// details`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                event_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let event_id = event_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/events/{}/details",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
                encode_path(&event_id.to_string()),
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
                operation_id: "waiting_room_preview_active_event_details",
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

    ///Builder for [`Client::waiting_room_list_waiting_room_rules`]
    ///
    ///[`Client::waiting_room_list_waiting_room_rules`]: crate::Client::waiting_room_list_waiting_room_rules
    #[derive(Debug, Clone)]
    pub struct WaitingRoomListWaitingRoomRules<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
    }
    impl<'a> WaitingRoomListWaitingRoomRules<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/rules`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/rules",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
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
                operation_id: "waiting_room_list_waiting_room_rules",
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

    ///Builder for [`Client::waiting_room_replace_waiting_room_rules`]
    ///
    ///[`Client::waiting_room_replace_waiting_room_rules`]: crate::Client::waiting_room_replace_waiting_room_rules
    #[derive(Debug, Clone)]
    pub struct WaitingRoomReplaceWaitingRoomRules<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        body: Result<types::WaitingroomUpdateRules, String>,
    }
    impl<'a> WaitingRoomReplaceWaitingRoomRules<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomUpdateRules>,
        {
            self.body = value
                .try_into()
                .map_err(|_| "conversion to `WaitingroomUpdateRules` for body failed".to_string());
            self
        }

        ///Sends a `PUT` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/rules`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/rules",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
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
                operation_id: "waiting_room_replace_waiting_room_rules",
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

    ///Builder for [`Client::waiting_room_create_waiting_room_rule`]
    ///
    ///[`Client::waiting_room_create_waiting_room_rule`]: crate::Client::waiting_room_create_waiting_room_rule
    #[derive(Debug, Clone)]
    pub struct WaitingRoomCreateWaitingRoomRule<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        body: Result<types::builder::WaitingroomCreateRule, String>,
    }
    impl<'a> WaitingRoomCreateWaitingRoomRule<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomCreateRule>,
            <V as std::convert::TryInto<types::WaitingroomCreateRule>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `WaitingroomCreateRule` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::WaitingroomCreateRule,
            ) -> types::builder::WaitingroomCreateRule,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/rules`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::WaitingroomCreateRule::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/rules",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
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
                operation_id: "waiting_room_create_waiting_room_rule",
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

    ///Builder for [`Client::waiting_room_delete_waiting_room_rule`]
    ///
    ///[`Client::waiting_room_delete_waiting_room_rule`]: crate::Client::waiting_room_delete_waiting_room_rule
    #[derive(Debug, Clone)]
    pub struct WaitingRoomDeleteWaitingRoomRule<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        rule_id: Result<types::WaitingroomRuleId, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> WaitingRoomDeleteWaitingRoomRule<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                rule_id: Err("rule_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn rule_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomRuleId>,
        {
            self.rule_id = value
                .try_into()
                .map_err(|_| "conversion to `WaitingroomRuleId` for rule_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: serde_json :: Map < :: std :: string :: String , :: serde_json :: Value >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `DELETE` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/rules/{rule_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                rule_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let rule_id = rule_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/rules/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
                encode_path(&rule_id.to_string()),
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
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "waiting_room_delete_waiting_room_rule",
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

    ///Builder for [`Client::waiting_room_patch_waiting_room_rule`]
    ///
    ///[`Client::waiting_room_patch_waiting_room_rule`]: crate::Client::waiting_room_patch_waiting_room_rule
    #[derive(Debug, Clone)]
    pub struct WaitingRoomPatchWaitingRoomRule<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
        rule_id: Result<types::WaitingroomRuleId, String>,
        body: Result<types::builder::WaitingroomPatchRule, String>,
    }
    impl<'a> WaitingRoomPatchWaitingRoomRule<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
                rule_id: Err("rule_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        pub fn rule_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomRuleId>,
        {
            self.rule_id = value
                .try_into()
                .map_err(|_| "conversion to `WaitingroomRuleId` for rule_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomPatchRule>,
            <V as std::convert::TryInto<types::WaitingroomPatchRule>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `WaitingroomPatchRule` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::WaitingroomPatchRule,
            ) -> types::builder::WaitingroomPatchRule,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PATCH` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/rules/{rule_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
                rule_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let rule_id = rule_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::WaitingroomPatchRule::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/rules/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
                encode_path(&rule_id.to_string()),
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
                operation_id: "waiting_room_patch_waiting_room_rule",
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

    ///Builder for [`Client::waiting_room_get_waiting_room_status`]
    ///
    ///[`Client::waiting_room_get_waiting_room_status`]: crate::Client::waiting_room_get_waiting_room_status
    #[derive(Debug, Clone)]
    pub struct WaitingRoomGetWaitingRoomStatus<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::WaitingroomIdentifier, String>,
        waiting_room_id: Result<types::WaitingroomWaitingRoomId, String>,
    }
    impl<'a> WaitingRoomGetWaitingRoomStatus<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                waiting_room_id: Err("waiting_room_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn waiting_room_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WaitingroomWaitingRoomId>,
        {
            self.waiting_room_id = value.try_into().map_err(|_| {
                "conversion to `WaitingroomWaitingRoomId` for waiting_room_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/waiting_rooms/{waiting_room_id}/status`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                waiting_room_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let waiting_room_id = waiting_room_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/waiting_rooms/{}/status",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&waiting_room_id.to_string()),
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
                operation_id: "waiting_room_get_waiting_room_status",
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
