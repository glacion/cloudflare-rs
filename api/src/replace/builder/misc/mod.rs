use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::replace_meeting`]
    ///
    ///[`Client::replace_meeting`]: crate::Client::replace_meeting
    #[derive(Debug, Clone)]
    pub struct ReplaceMeeting<'a> {
        client: &'a crate::Client,
        account_id: Result<types::RealtimekitAccountIdentifier, String>,
        app_id: Result<types::RealtimekitAppId, String>,
        meeting_id: Result<::uuid::Uuid, String>,
        body: Result<types::builder::ReplaceMeetingBody, String>,
    }
    impl<'a> ReplaceMeeting<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                app_id: Err("app_id was not initialized".to_string()),
                meeting_id: Err("meeting_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RealtimekitAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `RealtimekitAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn app_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RealtimekitAppId>,
        {
            self.app_id = value
                .try_into()
                .map_err(|_| "conversion to `RealtimekitAppId` for app_id failed".to_string());
            self
        }

        pub fn meeting_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::uuid::Uuid>,
        {
            self.meeting_id = value
                .try_into()
                .map_err(|_| "conversion to `:: uuid :: Uuid` for meeting_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ReplaceMeetingBody>,
            <V as std::convert::TryInto<types::ReplaceMeetingBody>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `ReplaceMeetingBody` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::ReplaceMeetingBody,
            ) -> types::builder::ReplaceMeetingBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to
        /// `/accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                app_id,
                meeting_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let app_id = app_id.map_err(Error::InvalidRequest)?;
            let meeting_id = meeting_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::ReplaceMeetingBody::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/realtime/kit/{}/meetings/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&app_id.to_string()),
                encode_path(&meeting_id.to_string()),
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
                operation_id: "replace_meeting",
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

    ///Builder for [`Client::replace_webhook`]
    ///
    ///[`Client::replace_webhook`]: crate::Client::replace_webhook
    #[derive(Debug, Clone)]
    pub struct ReplaceWebhook<'a> {
        client: &'a crate::Client,
        account_id: Result<types::RealtimekitAccountIdentifier, String>,
        app_id: Result<types::RealtimekitAppId, String>,
        webhook_id: Result<::std::string::String, String>,
        body: Result<types::builder::RealtimekitWebhookRequest, String>,
    }
    impl<'a> ReplaceWebhook<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                app_id: Err("app_id was not initialized".to_string()),
                webhook_id: Err("webhook_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RealtimekitAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `RealtimekitAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn app_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RealtimekitAppId>,
        {
            self.app_id = value
                .try_into()
                .map_err(|_| "conversion to `RealtimekitAppId` for app_id failed".to_string());
            self
        }

        pub fn webhook_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.webhook_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for webhook_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RealtimekitWebhookRequest>,
            <V as std::convert::TryInto<types::RealtimekitWebhookRequest>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `RealtimekitWebhookRequest` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::RealtimekitWebhookRequest,
            ) -> types::builder::RealtimekitWebhookRequest,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to
        /// `/accounts/{account_id}/realtime/kit/{app_id}/webhooks/{webhook_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                app_id,
                webhook_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let app_id = app_id.map_err(Error::InvalidRequest)?;
            let webhook_id = webhook_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::RealtimekitWebhookRequest::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/realtime/kit/{}/webhooks/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&app_id.to_string()),
                encode_path(&webhook_id.to_string()),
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
                operation_id: "replace_webhook",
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
