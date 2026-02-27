use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::request_review`]
    ///
    ///[`Client::request_review`]: crate::Client::request_review
    #[derive(Debug, Clone)]
    pub struct RequestReview<'a> {
        client: &'a crate::Client,
        account_id: Result<types::RequestReviewAccountId, String>,
        report_id: Result<::std::string::String, String>,
        body: Result<types::builder::AbuseReportsMitigationAppealRequest, String>,
    }
    impl<'a> RequestReview<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                report_id: Err("report_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RequestReviewAccountId>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `RequestReviewAccountId` for account_id failed".to_string()
            });
            self
        }

        pub fn report_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.report_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for report_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::AbuseReportsMitigationAppealRequest>,
            <V as std::convert::TryInto<types::AbuseReportsMitigationAppealRequest>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `AbuseReportsMitigationAppealRequest` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::AbuseReportsMitigationAppealRequest,
            ) -> types::builder::AbuseReportsMitigationAppealRequest,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to
        /// `/accounts/{account_id}/abuse-reports/{report_id}/mitigations/
        /// appeal`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                report_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let report_id = report_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::AbuseReportsMitigationAppealRequest::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/abuse-reports/{}/mitigations/appeal",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&report_id.to_string()),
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
                operation_id: "request_review",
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
