use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_post_reports_dataset_download_url`]
    ///
    ///[`Client::radar_post_reports_dataset_download_url`]: crate::Client::radar_post_reports_dataset_download_url
    #[derive(Debug, Clone)]
    pub struct RadarPostReportsDatasetDownloadUrl<'a> {
        client: &'a crate::Client,
        format: Result<types::RadarPostReportsDatasetDownloadUrlFormat, String>,
        body: Result<types::builder::RadarPostReportsDatasetDownloadUrlBody, String>,
    }
    impl<'a> RadarPostReportsDatasetDownloadUrl<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                format: Err("format was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarPostReportsDatasetDownloadUrlFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarPostReportsDatasetDownloadUrlFormat` for format failed"
                    .to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarPostReportsDatasetDownloadUrlBody>,
            <V as std::convert::TryInto<types::RadarPostReportsDatasetDownloadUrlBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `RadarPostReportsDatasetDownloadUrlBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::RadarPostReportsDatasetDownloadUrlBody,
            )
                -> types::builder::RadarPostReportsDatasetDownloadUrlBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/radar/datasets/download`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                format,
                body,
            } = self;
            let format = format.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::RadarPostReportsDatasetDownloadUrlBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/datasets/download", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("format", &format))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_post_reports_dataset_download_url",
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
