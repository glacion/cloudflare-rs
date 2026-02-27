use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::queues_get`]
    ///
    ///[`Client::queues_get`]: crate::Client::queues_get
    #[derive(Debug, Clone)]
    pub struct QueuesGet<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MqIdentifier, String>,
        queue_id: Result<types::MqIdentifier, String>,
    }
    impl<'a> QueuesGet<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                queue_id: Err("queue_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MqIdentifier>,
        {
            self.account_id = value
                .try_into()
                .map_err(|_| "conversion to `MqIdentifier` for account_id failed".to_string());
            self
        }

        pub fn queue_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MqIdentifier>,
        {
            self.queue_id = value
                .try_into()
                .map_err(|_| "conversion to `MqIdentifier` for queue_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/queues/{queue_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                queue_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let queue_id = queue_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/queues/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&queue_id.to_string()),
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
                operation_id: "queues_get",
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

    ///Builder for [`Client::queues_update`]
    ///
    ///[`Client::queues_update`]: crate::Client::queues_update
    #[derive(Debug, Clone)]
    pub struct QueuesUpdate<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MqIdentifier, String>,
        queue_id: Result<types::MqIdentifier, String>,
        body: Result<types::builder::MqQueue, String>,
    }
    impl<'a> QueuesUpdate<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                queue_id: Err("queue_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MqIdentifier>,
        {
            self.account_id = value
                .try_into()
                .map_err(|_| "conversion to `MqIdentifier` for account_id failed".to_string());
            self
        }

        pub fn queue_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MqIdentifier>,
        {
            self.queue_id = value
                .try_into()
                .map_err(|_| "conversion to `MqIdentifier` for queue_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MqQueue>,
            <V as std::convert::TryInto<types::MqQueue>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `MqQueue` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(types::builder::MqQueue) -> types::builder::MqQueue,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/accounts/{account_id}/queues/{queue_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                queue_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let queue_id = queue_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::MqQueue::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/queues/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&queue_id.to_string()),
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
                operation_id: "queues_update",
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
