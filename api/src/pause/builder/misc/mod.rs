use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::pause_resume_stop_recording`]
    ///
    ///[`Client::pause_resume_stop_recording`]: crate::Client::pause_resume_stop_recording
    #[derive(Debug, Clone)]
    pub struct PauseResumeStopRecording<'a> {
        client: &'a crate::Client,
        account_id: Result<types::RealtimekitAccountIdentifier, String>,
        app_id: Result<types::PauseResumeStopRecordingAppId, String>,
        recording_id: Result<::std::string::String, String>,
        body: Result<types::builder::PauseResumeStopRecordingBody, String>,
    }
    impl<'a> PauseResumeStopRecording<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                app_id: Err("app_id was not initialized".to_string()),
                recording_id: Err("recording_id was not initialized".to_string()),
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
            V: std::convert::TryInto<types::PauseResumeStopRecordingAppId>,
        {
            self.app_id = value.try_into().map_err(|_| {
                "conversion to `PauseResumeStopRecordingAppId` for app_id failed".to_string()
            });
            self
        }

        pub fn recording_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.recording_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for recording_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::PauseResumeStopRecordingBody>,
            <V as std::convert::TryInto<types::PauseResumeStopRecordingBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `PauseResumeStopRecordingBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::PauseResumeStopRecordingBody,
            ) -> types::builder::PauseResumeStopRecordingBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to
        /// `/accounts/{account_id}/realtime/kit/{app_id}/recordings/
        /// {recording_id}`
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
                recording_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let app_id = app_id.map_err(Error::InvalidRequest)?;
            let recording_id = recording_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::PauseResumeStopRecordingBody::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/realtime/kit/{}/recordings/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&app_id.to_string()),
                encode_path(&recording_id.to_string()),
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
                operation_id: "pause_resume_stop_recording",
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
