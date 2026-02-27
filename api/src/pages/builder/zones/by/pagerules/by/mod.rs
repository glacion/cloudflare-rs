use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::page_rules_get_a_page_rule`]
    ///
    ///[`Client::page_rules_get_a_page_rule`]: crate::Client::page_rules_get_a_page_rule
    #[derive(Debug, Clone)]
    pub struct PageRulesGetAPageRule<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZonesSchemasIdentifier, String>,
        pagerule_id: Result<types::ZonesSchemasIdentifier, String>,
    }
    impl<'a> PageRulesGetAPageRule<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                pagerule_id: Err("pagerule_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesSchemasIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `ZonesSchemasIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn pagerule_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesSchemasIdentifier>,
        {
            self.pagerule_id = value.try_into().map_err(|_| {
                "conversion to `ZonesSchemasIdentifier` for pagerule_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/pagerules/{pagerule_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                pagerule_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let pagerule_id = pagerule_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/pagerules/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&pagerule_id.to_string()),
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
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "page_rules_get_a_page_rule",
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

    ///Builder for [`Client::page_rules_update_a_page_rule`]
    ///
    ///[`Client::page_rules_update_a_page_rule`]: crate::Client::page_rules_update_a_page_rule
    #[derive(Debug, Clone)]
    pub struct PageRulesUpdateAPageRule<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ZonesSchemasIdentifier, String>,
        pagerule_id: Result<types::ZonesSchemasIdentifier, String>,
        body: Result<types::builder::PageRulesUpdateAPageRuleBody, String>,
    }
    impl<'a> PageRulesUpdateAPageRule<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                pagerule_id: Err("pagerule_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesSchemasIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `ZonesSchemasIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn pagerule_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZonesSchemasIdentifier>,
        {
            self.pagerule_id = value.try_into().map_err(|_| {
                "conversion to `ZonesSchemasIdentifier` for pagerule_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::PageRulesUpdateAPageRuleBody>,
            <V as std::convert::TryInto<types::PageRulesUpdateAPageRuleBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `PageRulesUpdateAPageRuleBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::PageRulesUpdateAPageRuleBody,
            ) -> types::builder::PageRulesUpdateAPageRuleBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/zones/{zone_id}/pagerules/{pagerule_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                pagerule_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let pagerule_id = pagerule_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::PageRulesUpdateAPageRuleBody::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/pagerules/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&pagerule_id.to_string()),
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
                operation_id: "page_rules_update_a_page_rule",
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
