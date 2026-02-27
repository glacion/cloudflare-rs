use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::list_abuse_reports`]
    ///
    ///[`Client::list_abuse_reports`]: crate::Client::list_abuse_reports
    #[derive(Debug, Clone)]
    pub struct ListAbuseReports<'a> {
        client: &'a crate::Client,
        account_id: Result<types::ListAbuseReportsAccountId, String>,
        created_after: Result<::std::string::String, String>,
        created_before: Result<::std::string::String, String>,
        domain: Result<::std::string::String, String>,
        mitigation_status: Result<types::AbuseReportsMitigationStatus, String>,
        page: Result<i64, String>,
        per_page: Result<i64, String>,
        sort: Result<::std::string::String, String>,
        status: Result<types::AbuseReportsReportStatus, String>,
        type_: Result<types::AbuseReportsReportType, String>,
    }
    impl<'a> ListAbuseReports<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                created_after: Err("created_after was not initialized".to_string()),
                created_before: Err("created_before was not initialized".to_string()),
                domain: Err("domain was not initialized".to_string()),
                mitigation_status: Err("mitigation_status was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                sort: Err("sort was not initialized".to_string()),
                status: Err("status was not initialized".to_string()),
                type_: Err("type_ was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ListAbuseReportsAccountId>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `ListAbuseReportsAccountId` for account_id failed".to_string()
            });
            self
        }

        pub fn created_after<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.created_after = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for created_after failed".to_string()
            });
            self
        }

        pub fn created_before<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.created_before = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for created_before failed".to_string()
            });
            self
        }

        pub fn domain<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.domain = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for domain failed".to_string()
            });
            self
        }

        pub fn mitigation_status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::AbuseReportsMitigationStatus>,
        {
            self.mitigation_status = value.try_into().map_err(|_| {
                "conversion to `AbuseReportsMitigationStatus` for mitigation_status failed"
                    .to_string()
            });
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `i64` for page failed".to_string());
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

        pub fn sort<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.sort = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for sort failed".to_string()
            });
            self
        }

        pub fn status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::AbuseReportsReportStatus>,
        {
            self.status = value.try_into().map_err(|_| {
                "conversion to `AbuseReportsReportStatus` for status failed".to_string()
            });
            self
        }

        pub fn type_<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::AbuseReportsReportType>,
        {
            self.type_ = value
                .try_into()
                .map_err(|_| "conversion to `AbuseReportsReportType` for type_ failed".to_string());
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/abuse-reports`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                created_after,
                created_before,
                domain,
                mitigation_status,
                page,
                per_page,
                sort,
                status,
                type_,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let created_after = created_after.map_err(Error::InvalidRequest)?;
            let created_before = created_before.map_err(Error::InvalidRequest)?;
            let domain = domain.map_err(Error::InvalidRequest)?;
            let mitigation_status = mitigation_status.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let sort = sort.map_err(Error::InvalidRequest)?;
            let status = status.map_err(Error::InvalidRequest)?;
            let type_ = type_.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/abuse-reports",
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
                .query(&progenitor_client::QueryParam::new(
                    "created_after",
                    &created_after,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "created_before",
                    &created_before,
                ))
                .query(&progenitor_client::QueryParam::new("domain", &domain))
                .query(&progenitor_client::QueryParam::new(
                    "mitigation_status",
                    &mitigation_status,
                ))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("sort", &sort))
                .query(&progenitor_client::QueryParam::new("status", &status))
                .query(&progenitor_client::QueryParam::new("type", &type_))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "list_abuse_reports",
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
