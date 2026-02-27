use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::stream_videos_upload_videos_from_a_url`]
    ///
    ///[`Client::stream_videos_upload_videos_from_a_url`]: crate::Client::stream_videos_upload_videos_from_a_url
    #[derive(Debug, Clone)]
    pub struct StreamVideosUploadVideosFromAUrl<'a> {
        client: &'a crate::Client,
        account_id: Result<types::StreamAccountIdentifier, String>,
        upload_creator: Result<types::StreamCreator, String>,
        body: Result<types::builder::StreamVideoCopyRequest, String>,
    }
    impl<'a> StreamVideosUploadVideosFromAUrl<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                upload_creator: Err("upload_creator was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::StreamAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `StreamAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn upload_creator<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::StreamCreator>,
        {
            self.upload_creator = value
                .try_into()
                .map_err(|_| "conversion to `StreamCreator` for upload_creator failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::StreamVideoCopyRequest>,
            <V as std::convert::TryInto<types::StreamVideoCopyRequest>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `StreamVideoCopyRequest` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::StreamVideoCopyRequest,
            ) -> types::builder::StreamVideoCopyRequest,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/stream/copy`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                upload_creator,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let upload_creator = upload_creator.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::StreamVideoCopyRequest::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/stream/copy",
                client.baseurl,
                encode_path(&account_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            header_map.append("Upload-Creator", upload_creator.to_string().try_into()?);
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
                operation_id: "stream_videos_upload_videos_from_a_url",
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
