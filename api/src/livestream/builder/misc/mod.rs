use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::livestream_session_details`]
    ///
    ///[`Client::livestream_session_details`]: crate::Client::livestream_session_details
    #[derive(Debug, Clone)]
    pub struct LivestreamSessionDetails<'a> {
        client: &'a crate::Client,
        account_id: Result<types::RealtimekitAccountIdentifier, String>,
        app_id: Result<types::RealtimekitAppId, String>,
        meeting_id: Result<::uuid::Uuid, String>,
        page_no: Result<i64, String>,
        per_page: Result<i64, String>,
    }
    impl<'a> LivestreamSessionDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                app_id: Err("app_id was not initialized".to_string()),
                meeting_id: Err("meeting_id was not initialized".to_string()),
                page_no: Err("page_no was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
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

        pub fn page_no<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.page_no = value
                .try_into()
                .map_err(|_| "conversion to `i64` for page_no failed".to_string());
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

        ///Sends a `GET` request to
        /// `/accounts/{account_id}/realtime/kit/{app_id}/meetings/{meeting_id}/
        /// livestream`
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
                page_no,
                per_page,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let app_id = app_id.map_err(Error::InvalidRequest)?;
            let meeting_id = meeting_id.map_err(Error::InvalidRequest)?;
            let page_no = page_no.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/realtime/kit/{}/meetings/{}/livestream",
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
                .get(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .query(&progenitor_client::QueryParam::new("page_no", &page_no))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "livestream_session_details",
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
