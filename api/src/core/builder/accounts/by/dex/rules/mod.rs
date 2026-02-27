use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::list_dex_rules`]
    ///
    ///[`Client::list_dex_rules`]: crate::Client::list_dex_rules
    #[derive(Debug, Clone)]
    pub struct ListDexRules<'a> {
        client: &'a crate::Client,
        account_id: Result<types::DigitalExperienceMonitoringAccountIdentifier, String>,
        name: Result<::std::string::String, String>,
        page: Result<f64, String>,
        per_page: Result<f64, String>,
        sort_by: Result<types::ListDexRulesSortBy, String>,
        sort_order: Result<types::ListDexRulesSortOrder, String>,
    }
    impl<'a> ListDexRules<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                sort_by: Err("sort_by was not initialized".to_string()),
                sort_order: Err("sort_order was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DigitalExperienceMonitoringAccountIdentifier>,
        {
            self . account_id = value . try_into () . map_err (| _ | "conversion to `DigitalExperienceMonitoringAccountIdentifier` for account_id failed" . to_string ()) ;
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name failed".to_string()
            });
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `f64` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `f64` for per_page failed".to_string());
            self
        }

        pub fn sort_by<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ListDexRulesSortBy>,
        {
            self.sort_by = value
                .try_into()
                .map_err(|_| "conversion to `ListDexRulesSortBy` for sort_by failed".to_string());
            self
        }

        pub fn sort_order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ListDexRulesSortOrder>,
        {
            self.sort_order = value.try_into().map_err(|_| {
                "conversion to `ListDexRulesSortOrder` for sort_order failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/dex/rules`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                name,
                page,
                per_page,
                sort_by,
                sort_order,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let sort_by = sort_by.map_err(Error::InvalidRequest)?;
            let sort_order = sort_order.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/dex/rules",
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
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("sort_by", &sort_by))
                .query(&progenitor_client::QueryParam::new(
                    "sort_order",
                    &sort_order,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "list_dex_rules",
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

    ///Builder for [`Client::create_dex_rule`]
    ///
    ///[`Client::create_dex_rule`]: crate::Client::create_dex_rule
    #[derive(Debug, Clone)]
    pub struct CreateDexRule<'a> {
        client: &'a crate::Client,
        account_id: Result<types::DigitalExperienceMonitoringAccountIdentifier, String>,
        body: Result<types::builder::DigitalExperienceMonitoringCreateRuleBody, String>,
    }
    impl<'a> CreateDexRule<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DigitalExperienceMonitoringAccountIdentifier>,
        {
            self . account_id = value . try_into () . map_err (| _ | "conversion to `DigitalExperienceMonitoringAccountIdentifier` for account_id failed" . to_string ()) ;
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DigitalExperienceMonitoringCreateRuleBody>,
            <V as std::convert::TryInto<types::DigitalExperienceMonitoringCreateRuleBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `DigitalExperienceMonitoringCreateRuleBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::DigitalExperienceMonitoringCreateRuleBody,
            )
                -> types::builder::DigitalExperienceMonitoringCreateRuleBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/dex/rules`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::DigitalExperienceMonitoringCreateRuleBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/dex/rules",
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
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "create_dex_rule",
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
