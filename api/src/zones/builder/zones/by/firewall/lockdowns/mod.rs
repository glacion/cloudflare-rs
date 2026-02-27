use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::zone_lockdown_list_zone_lockdown_rules`]
    ///
    ///[`Client::zone_lockdown_list_zone_lockdown_rules`]: crate::Client::zone_lockdown_list_zone_lockdown_rules
    #[derive(Debug, Clone)]
    pub struct ZoneLockdownListZoneLockdownRules<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FirewallIdentifier, String>,
        created_on: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        description: Result<types::FirewallSchemasDescriptionSearch, String>,
        description_search: Result<::std::string::String, String>,
        ip: Result<types::FirewallIpSearch, String>,
        ip_range_search: Result<types::FirewallIpRangeSearch, String>,
        ip_search: Result<::std::string::String, String>,
        modified_on: Result<types::FirewallModifiedOn, String>,
        page: Result<f64, String>,
        per_page: Result<f64, String>,
        priority: Result<types::FirewallSchemasPriority, String>,
        uri_search: Result<types::FirewallUriSearch, String>,
    }
    impl<'a> ZoneLockdownListZoneLockdownRules<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                created_on: Err("created_on was not initialized".to_string()),
                description: Err("description was not initialized".to_string()),
                description_search: Err("description_search was not initialized".to_string()),
                ip: Err("ip was not initialized".to_string()),
                ip_range_search: Err("ip_range_search was not initialized".to_string()),
                ip_search: Err("ip_search was not initialized".to_string()),
                modified_on: Err("modified_on was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                priority: Err("priority was not initialized".to_string()),
                uri_search: Err("uri_search was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `FirewallIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn created_on<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
        {
            self . created_on = value . try_into () . map_err (| _ | "conversion to `:: chrono :: DateTime < :: chrono :: offset :: Utc >` for created_on failed" . to_string ()) ;
            self
        }

        pub fn description<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallSchemasDescriptionSearch>,
        {
            self.description = value.try_into().map_err(|_| {
                "conversion to `FirewallSchemasDescriptionSearch` for description failed"
                    .to_string()
            });
            self
        }

        pub fn description_search<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.description_search = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for description_search failed"
                    .to_string()
            });
            self
        }

        pub fn ip<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallIpSearch>,
        {
            self.ip = value
                .try_into()
                .map_err(|_| "conversion to `FirewallIpSearch` for ip failed".to_string());
            self
        }

        pub fn ip_range_search<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallIpRangeSearch>,
        {
            self.ip_range_search = value.try_into().map_err(|_| {
                "conversion to `FirewallIpRangeSearch` for ip_range_search failed".to_string()
            });
            self
        }

        pub fn ip_search<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.ip_search = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for ip_search failed".to_string()
            });
            self
        }

        pub fn modified_on<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallModifiedOn>,
        {
            self.modified_on = value.try_into().map_err(|_| {
                "conversion to `FirewallModifiedOn` for modified_on failed".to_string()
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

        pub fn priority<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallSchemasPriority>,
        {
            self.priority = value.try_into().map_err(|_| {
                "conversion to `FirewallSchemasPriority` for priority failed".to_string()
            });
            self
        }

        pub fn uri_search<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallUriSearch>,
        {
            self.uri_search = value
                .try_into()
                .map_err(|_| "conversion to `FirewallUriSearch` for uri_search failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/firewall/lockdowns`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                created_on,
                description,
                description_search,
                ip,
                ip_range_search,
                ip_search,
                modified_on,
                page,
                per_page,
                priority,
                uri_search,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let created_on = created_on.map_err(Error::InvalidRequest)?;
            let description = description.map_err(Error::InvalidRequest)?;
            let description_search = description_search.map_err(Error::InvalidRequest)?;
            let ip = ip.map_err(Error::InvalidRequest)?;
            let ip_range_search = ip_range_search.map_err(Error::InvalidRequest)?;
            let ip_search = ip_search.map_err(Error::InvalidRequest)?;
            let modified_on = modified_on.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let priority = priority.map_err(Error::InvalidRequest)?;
            let uri_search = uri_search.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/firewall/lockdowns",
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
                .query(&progenitor_client::QueryParam::new(
                    "created_on",
                    &created_on,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "description",
                    &description,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "description_search",
                    &description_search,
                ))
                .query(&progenitor_client::QueryParam::new("ip", &ip))
                .query(&progenitor_client::QueryParam::new(
                    "ip_range_search",
                    &ip_range_search,
                ))
                .query(&progenitor_client::QueryParam::new("ip_search", &ip_search))
                .query(&progenitor_client::QueryParam::new(
                    "modified_on",
                    &modified_on,
                ))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("priority", &priority))
                .query(&progenitor_client::QueryParam::new(
                    "uri_search",
                    &uri_search,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "zone_lockdown_list_zone_lockdown_rules",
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

    ///Builder for [`Client::zone_lockdown_create_a_zone_lockdown_rule`]
    ///
    ///[`Client::zone_lockdown_create_a_zone_lockdown_rule`]: crate::Client::zone_lockdown_create_a_zone_lockdown_rule
    #[derive(Debug, Clone)]
    pub struct ZoneLockdownCreateAZoneLockdownRule<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::FirewallIdentifier, String>,
        body: Result<types::builder::ZoneLockdownCreateAZoneLockdownRuleBody, String>,
    }
    impl<'a> ZoneLockdownCreateAZoneLockdownRule<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::FirewallIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `FirewallIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZoneLockdownCreateAZoneLockdownRuleBody>,
            <V as std::convert::TryInto<types::ZoneLockdownCreateAZoneLockdownRuleBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `ZoneLockdownCreateAZoneLockdownRuleBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::ZoneLockdownCreateAZoneLockdownRuleBody,
            )
                -> types::builder::ZoneLockdownCreateAZoneLockdownRuleBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/zones/{zone_id}/firewall/lockdowns`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::ZoneLockdownCreateAZoneLockdownRuleBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/firewall/lockdowns",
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
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "zone_lockdown_create_a_zone_lockdown_rule",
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
