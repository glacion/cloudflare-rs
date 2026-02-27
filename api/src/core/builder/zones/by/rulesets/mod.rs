use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::list_zone_rulesets`]
    ///
    ///[`Client::list_zone_rulesets`]: crate::Client::list_zone_rulesets
    #[derive(Debug, Clone)]
    pub struct ListZoneRulesets<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::RulesetsZoneId, String>,
        cursor: Result<types::RulesetsCursor, String>,
        per_page: Result<types::RulesetsPerPage, String>,
    }
    impl<'a> ListZoneRulesets<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                cursor: Err("cursor was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RulesetsZoneId>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `RulesetsZoneId` for zone_id failed".to_string());
            self
        }

        pub fn cursor<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RulesetsCursor>,
        {
            self.cursor = value
                .try_into()
                .map_err(|_| "conversion to `RulesetsCursor` for cursor failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RulesetsPerPage>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `RulesetsPerPage` for per_page failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/rulesets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                cursor,
                per_page,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let cursor = cursor.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/rulesets",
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
                .query(&progenitor_client::QueryParam::new("cursor", &cursor))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "list_zone_rulesets",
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

    ///Builder for [`Client::create_zone_ruleset`]
    ///
    ///[`Client::create_zone_ruleset`]: crate::Client::create_zone_ruleset
    #[derive(Debug, Clone)]
    pub struct CreateZoneRuleset<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::RulesetsZoneId, String>,
        body: Result<types::builder::CreateZoneRulesetBody, String>,
    }
    impl<'a> CreateZoneRuleset<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RulesetsZoneId>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `RulesetsZoneId` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CreateZoneRulesetBody>,
            <V as std::convert::TryInto<types::CreateZoneRulesetBody>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `CreateZoneRulesetBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::CreateZoneRulesetBody,
            ) -> types::builder::CreateZoneRulesetBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/zones/{zone_id}/rulesets`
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
                .and_then(|v| types::CreateZoneRulesetBody::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/rulesets",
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
                operation_id: "create_zone_ruleset",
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

mod by;

pub use by::*;
