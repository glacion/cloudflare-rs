use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::r2_list_buckets`]
    ///
    ///[`Client::r2_list_buckets`]: crate::Client::r2_list_buckets
    #[derive(Debug, Clone)]
    pub struct R2ListBuckets<'a> {
        client: &'a crate::Client,
        account_id: Result<types::R2AccountIdentifier, String>,
        cursor: Result<::std::string::String, String>,
        direction: Result<types::R2ListBucketsDirection, String>,
        name_contains: Result<::std::string::String, String>,
        order: Result<types::R2ListBucketsOrder, String>,
        per_page: Result<f64, String>,
        start_after: Result<::std::string::String, String>,
        cf_r2_jurisdiction: Result<types::R2Jurisdiction, String>,
    }
    impl<'a> R2ListBuckets<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                cursor: Err("cursor was not initialized".to_string()),
                direction: Err("direction was not initialized".to_string()),
                name_contains: Err("name_contains was not initialized".to_string()),
                order: Err("order was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                start_after: Err("start_after was not initialized".to_string()),
                cf_r2_jurisdiction: Err("cf_r2_jurisdiction was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::R2AccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `R2AccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn cursor<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.cursor = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for cursor failed".to_string()
            });
            self
        }

        pub fn direction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::R2ListBucketsDirection>,
        {
            self.direction = value.try_into().map_err(|_| {
                "conversion to `R2ListBucketsDirection` for direction failed".to_string()
            });
            self
        }

        pub fn name_contains<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name_contains = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name_contains failed".to_string()
            });
            self
        }

        pub fn order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::R2ListBucketsOrder>,
        {
            self.order = value
                .try_into()
                .map_err(|_| "conversion to `R2ListBucketsOrder` for order failed".to_string());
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

        pub fn start_after<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.start_after = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for start_after failed".to_string()
            });
            self
        }

        pub fn cf_r2_jurisdiction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::R2Jurisdiction>,
        {
            self.cf_r2_jurisdiction = value.try_into().map_err(|_| {
                "conversion to `R2Jurisdiction` for cf_r2_jurisdiction failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/r2/buckets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                cursor,
                direction,
                name_contains,
                order,
                per_page,
                start_after,
                cf_r2_jurisdiction,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let cursor = cursor.map_err(Error::InvalidRequest)?;
            let direction = direction.map_err(Error::InvalidRequest)?;
            let name_contains = name_contains.map_err(Error::InvalidRequest)?;
            let order = order.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let start_after = start_after.map_err(Error::InvalidRequest)?;
            let cf_r2_jurisdiction = cf_r2_jurisdiction.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/r2/buckets",
                client.baseurl,
                encode_path(&account_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            header_map.append(
                "cf-r2-jurisdiction",
                cf_r2_jurisdiction.to_string().try_into()?,
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .query(&progenitor_client::QueryParam::new("cursor", &cursor))
                .query(&progenitor_client::QueryParam::new("direction", &direction))
                .query(&progenitor_client::QueryParam::new(
                    "name_contains",
                    &name_contains,
                ))
                .query(&progenitor_client::QueryParam::new("order", &order))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new(
                    "start_after",
                    &start_after,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "r2_list_buckets",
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

    ///Builder for [`Client::r2_create_bucket`]
    ///
    ///[`Client::r2_create_bucket`]: crate::Client::r2_create_bucket
    #[derive(Debug, Clone)]
    pub struct R2CreateBucket<'a> {
        client: &'a crate::Client,
        account_id: Result<types::R2AccountIdentifier, String>,
        cf_r2_jurisdiction: Result<types::R2Jurisdiction, String>,
        body: Result<types::builder::R2CreateBucketBody, String>,
    }
    impl<'a> R2CreateBucket<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                cf_r2_jurisdiction: Err("cf_r2_jurisdiction was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::R2AccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `R2AccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn cf_r2_jurisdiction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::R2Jurisdiction>,
        {
            self.cf_r2_jurisdiction = value.try_into().map_err(|_| {
                "conversion to `R2Jurisdiction` for cf_r2_jurisdiction failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::R2CreateBucketBody>,
            <V as std::convert::TryInto<types::R2CreateBucketBody>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `R2CreateBucketBody` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::R2CreateBucketBody,
            ) -> types::builder::R2CreateBucketBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/r2/buckets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                cf_r2_jurisdiction,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let cf_r2_jurisdiction = cf_r2_jurisdiction.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::R2CreateBucketBody::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/r2/buckets",
                client.baseurl,
                encode_path(&account_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            header_map.append(
                "cf-r2-jurisdiction",
                cf_r2_jurisdiction.to_string().try_into()?,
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
                operation_id: "r2_create_bucket",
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
