use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::regenerate_token`]
    ///
    ///[`Client::regenerate_token`]: crate::Client::regenerate_token
    #[derive(Debug, Clone)]
    pub struct RegenerateToken<'a> {
        client: &'a crate::Client,
        account_id: Result<types::RealtimekitAccountIdentifier, String>,
        app_id: Result<types::RealtimekitAppId, String>,
        meeting_id: Result<::uuid::Uuid, String>,
        participant_id: Result<::std::string::String, String>,
    }
    impl<'a> RegenerateToken<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                app_id: Err("app_id was not initialized".to_string()),
                meeting_id: Err("meeting_id was not initialized".to_string()),
                participant_id: Err("participant_id was not initialized".to_string()),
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

        pub fn participant_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.participant_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for participant_id failed".to_string()
            });
            self
        }

        ///Sends a `POST` request to
        /// `/accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}/
        /// participants/{participant_id}/token`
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
                participant_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let app_id = app_id.map_err(Error::InvalidRequest)?;
            let meeting_id = meeting_id.map_err(Error::InvalidRequest)?;
            let participant_id = participant_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/realtime/kit/{}/meetings/{}/participants/{}/token",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&app_id.to_string()),
                encode_path(&meeting_id.to_string()),
                encode_path(&participant_id.to_string()),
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
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "regenerate_token",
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
