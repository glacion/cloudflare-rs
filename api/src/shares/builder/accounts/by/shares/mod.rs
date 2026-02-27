use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::shares_list`]
    ///
    ///[`Client::shares_list`]: crate::Client::shares_list
    #[derive(Debug, Clone)]
    pub struct SharesList<'a> {
        client: &'a crate::Client,
        account_id: Result<types::ResourceSharingAccountId, String>,
        direction: Result<types::SharesListDirection, String>,
        include_recipient_counts: Result<bool, String>,
        include_resources: Result<bool, String>,
        kind: Result<types::ResourceSharingShareKind, String>,
        order: Result<types::SharesListOrder, String>,
        page: Result<u64, String>,
        per_page: Result<i64, String>,
        resource_types: Result<::std::vec::Vec<types::ResourceSharingResourceType>, String>,
        status: Result<types::ResourceSharingShareStatus, String>,
        target_type: Result<types::ResourceSharingShareTargetType, String>,
    }
    impl<'a> SharesList<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                direction: Err("direction was not initialized".to_string()),
                include_recipient_counts: Err(
                    "include_recipient_counts was not initialized".to_string()
                ),
                include_resources: Err("include_resources was not initialized".to_string()),
                kind: Err("kind was not initialized".to_string()),
                order: Err("order was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                resource_types: Err("resource_types was not initialized".to_string()),
                status: Err("status was not initialized".to_string()),
                target_type: Err("target_type was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingAccountId>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `ResourceSharingAccountId` for account_id failed".to_string()
            });
            self
        }

        pub fn direction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SharesListDirection>,
        {
            self.direction = value.try_into().map_err(|_| {
                "conversion to `SharesListDirection` for direction failed".to_string()
            });
            self
        }

        pub fn include_recipient_counts<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.include_recipient_counts = value.try_into().map_err(|_| {
                "conversion to `bool` for include_recipient_counts failed".to_string()
            });
            self
        }

        pub fn include_resources<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.include_resources = value
                .try_into()
                .map_err(|_| "conversion to `bool` for include_resources failed".to_string());
            self
        }

        pub fn kind<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingShareKind>,
        {
            self.kind = value.try_into().map_err(|_| {
                "conversion to `ResourceSharingShareKind` for kind failed".to_string()
            });
            self
        }

        pub fn order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SharesListOrder>,
        {
            self.order = value
                .try_into()
                .map_err(|_| "conversion to `SharesListOrder` for order failed".to_string());
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<u64>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `u64` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `i64` for per_page failed".to_string());
            self
        }

        pub fn resource_types<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::ResourceSharingResourceType>>,
        {
            self . resource_types = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < ResourceSharingResourceType >` for resource_types failed" . to_string ()) ;
            self
        }

        pub fn status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingShareStatus>,
        {
            self.status = value.try_into().map_err(|_| {
                "conversion to `ResourceSharingShareStatus` for status failed".to_string()
            });
            self
        }

        pub fn target_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingShareTargetType>,
        {
            self.target_type = value.try_into().map_err(|_| {
                "conversion to `ResourceSharingShareTargetType` for target_type failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/shares`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                direction,
                include_recipient_counts,
                include_resources,
                kind,
                order,
                page,
                per_page,
                resource_types,
                status,
                target_type,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let direction = direction.map_err(Error::InvalidRequest)?;
            let include_recipient_counts =
                include_recipient_counts.map_err(Error::InvalidRequest)?;
            let include_resources = include_resources.map_err(Error::InvalidRequest)?;
            let kind = kind.map_err(Error::InvalidRequest)?;
            let order = order.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let resource_types = resource_types.map_err(Error::InvalidRequest)?;
            let status = status.map_err(Error::InvalidRequest)?;
            let target_type = target_type.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/shares",
                client.baseurl,
                encode_path(&account_id.to_string()),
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
                .query(&progenitor_client::QueryParam::new("direction", &direction))
                .query(&progenitor_client::QueryParam::new(
                    "include_recipient_counts",
                    &include_recipient_counts,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "include_resources",
                    &include_resources,
                ))
                .query(&progenitor_client::QueryParam::new("kind", &kind))
                .query(&progenitor_client::QueryParam::new("order", &order))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new(
                    "resource_types",
                    &resource_types,
                ))
                .query(&progenitor_client::QueryParam::new("status", &status))
                .query(&progenitor_client::QueryParam::new(
                    "target_type",
                    &target_type,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "shares_list",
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

    ///Builder for [`Client::share_create`]
    ///
    ///[`Client::share_create`]: crate::Client::share_create
    #[derive(Debug, Clone)]
    pub struct ShareCreate<'a> {
        client: &'a crate::Client,
        account_id: Result<types::ResourceSharingAccountId, String>,
        body: Result<types::builder::ResourceSharingCreateShareRequest, String>,
    }
    impl<'a> ShareCreate<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingAccountId>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `ResourceSharingAccountId` for account_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ResourceSharingCreateShareRequest>,
            <V as std::convert::TryInto<types::ResourceSharingCreateShareRequest>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `ResourceSharingCreateShareRequest` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::ResourceSharingCreateShareRequest,
            ) -> types::builder::ResourceSharingCreateShareRequest,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/shares`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::ResourceSharingCreateShareRequest::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/shares",
                client.baseurl,
                encode_path(&account_id.to_string()),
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
                operation_id: "share_create",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                201u16 => ResponseValue::from_response(response).await,
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }

mod by;

pub use by::*;
