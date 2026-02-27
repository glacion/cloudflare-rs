use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_zone_security_center_insights`]
    ///
    ///[`Client::get_zone_security_center_insights`]: crate::Client::get_zone_security_center_insights
    #[derive(Debug, Clone)]
    pub struct GetZoneSecurityCenterInsights<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SecurityCenterIdentifier, String>,
        dismissed: Result<types::SecurityCenterDismissed, String>,
        issue_class: Result<types::SecurityCenterIssueClasses, String>,
        issue_class_neq: Result<types::SecurityCenterIssueClasses, String>,
        issue_type: Result<types::SecurityCenterIssueTypes, String>,
        issue_type_neq: Result<types::SecurityCenterIssueTypes, String>,
        page: Result<types::SecurityCenterPage, String>,
        per_page: Result<types::SecurityCenterPerPage, String>,
        product: Result<types::SecurityCenterProducts, String>,
        product_neq: Result<types::SecurityCenterProducts, String>,
        severity: Result<types::SecurityCenterSeverityQueryParam, String>,
        severity_neq: Result<types::SecurityCenterSeverityQueryParam, String>,
        subject: Result<types::SecurityCenterSubjects, String>,
        subject_neq: Result<types::SecurityCenterSubjects, String>,
    }
    impl<'a> GetZoneSecurityCenterInsights<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                dismissed: Err("dismissed was not initialized".to_string()),
                issue_class: Err("issue_class was not initialized".to_string()),
                issue_class_neq: Err("issue_class_neq was not initialized".to_string()),
                issue_type: Err("issue_type was not initialized".to_string()),
                issue_type_neq: Err("issue_type_neq was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                product: Err("product was not initialized".to_string()),
                product_neq: Err("product_neq was not initialized".to_string()),
                severity: Err("severity was not initialized".to_string()),
                severity_neq: Err("severity_neq was not initialized".to_string()),
                subject: Err("subject was not initialized".to_string()),
                subject_neq: Err("subject_neq was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn dismissed<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterDismissed>,
        {
            self.dismissed = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterDismissed` for dismissed failed".to_string()
            });
            self
        }

        pub fn issue_class<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterIssueClasses>,
        {
            self.issue_class = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterIssueClasses` for issue_class failed".to_string()
            });
            self
        }

        pub fn issue_class_neq<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterIssueClasses>,
        {
            self.issue_class_neq = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterIssueClasses` for issue_class_neq failed".to_string()
            });
            self
        }

        pub fn issue_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterIssueTypes>,
        {
            self.issue_type = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterIssueTypes` for issue_type failed".to_string()
            });
            self
        }

        pub fn issue_type_neq<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterIssueTypes>,
        {
            self.issue_type_neq = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterIssueTypes` for issue_type_neq failed".to_string()
            });
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterPage>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `SecurityCenterPage` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterPerPage>,
        {
            self.per_page = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterPerPage` for per_page failed".to_string()
            });
            self
        }

        pub fn product<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterProducts>,
        {
            self.product = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterProducts` for product failed".to_string()
            });
            self
        }

        pub fn product_neq<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterProducts>,
        {
            self.product_neq = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterProducts` for product_neq failed".to_string()
            });
            self
        }

        pub fn severity<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterSeverityQueryParam>,
        {
            self.severity = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterSeverityQueryParam` for severity failed".to_string()
            });
            self
        }

        pub fn severity_neq<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterSeverityQueryParam>,
        {
            self.severity_neq = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterSeverityQueryParam` for severity_neq failed"
                    .to_string()
            });
            self
        }

        pub fn subject<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterSubjects>,
        {
            self.subject = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterSubjects` for subject failed".to_string()
            });
            self
        }

        pub fn subject_neq<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecurityCenterSubjects>,
        {
            self.subject_neq = value.try_into().map_err(|_| {
                "conversion to `SecurityCenterSubjects` for subject_neq failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/security-center/insights`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                dismissed,
                issue_class,
                issue_class_neq,
                issue_type,
                issue_type_neq,
                page,
                per_page,
                product,
                product_neq,
                severity,
                severity_neq,
                subject,
                subject_neq,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let dismissed = dismissed.map_err(Error::InvalidRequest)?;
            let issue_class = issue_class.map_err(Error::InvalidRequest)?;
            let issue_class_neq = issue_class_neq.map_err(Error::InvalidRequest)?;
            let issue_type = issue_type.map_err(Error::InvalidRequest)?;
            let issue_type_neq = issue_type_neq.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let product = product.map_err(Error::InvalidRequest)?;
            let product_neq = product_neq.map_err(Error::InvalidRequest)?;
            let severity = severity.map_err(Error::InvalidRequest)?;
            let severity_neq = severity_neq.map_err(Error::InvalidRequest)?;
            let subject = subject.map_err(Error::InvalidRequest)?;
            let subject_neq = subject_neq.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/security-center/insights",
                client.baseurl,
                encode_path(&zone_id.to_string()),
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
                .query(&progenitor_client::QueryParam::new("dismissed", &dismissed))
                .query(&progenitor_client::QueryParam::new(
                    "issue_class",
                    &issue_class,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "issue_class~neq",
                    &issue_class_neq,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "issue_type",
                    &issue_type,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "issue_type~neq",
                    &issue_type_neq,
                ))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("product", &product))
                .query(&progenitor_client::QueryParam::new(
                    "product~neq",
                    &product_neq,
                ))
                .query(&progenitor_client::QueryParam::new("severity", &severity))
                .query(&progenitor_client::QueryParam::new(
                    "severity~neq",
                    &severity_neq,
                ))
                .query(&progenitor_client::QueryParam::new("subject", &subject))
                .query(&progenitor_client::QueryParam::new(
                    "subject~neq",
                    &subject_neq,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_zone_security_center_insights",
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
