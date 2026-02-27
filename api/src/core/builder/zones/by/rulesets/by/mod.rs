use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_zone_ruleset`]
    ///
    ///[`Client::get_zone_ruleset`]: crate::Client::get_zone_ruleset
    #[derive(Debug, Clone)]
    pub struct GetZoneRuleset<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::RulesetsZoneId, String>,
        ruleset_id: Result<types::RulesetsRulesetId, String>,
    }
    impl<'a> GetZoneRuleset<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                ruleset_id: Err("ruleset_id was not initialized".to_string()),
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

        pub fn ruleset_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RulesetsRulesetId>,
        {
            self.ruleset_id = value
                .try_into()
                .map_err(|_| "conversion to `RulesetsRulesetId` for ruleset_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/rulesets/{ruleset_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                ruleset_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let ruleset_id = ruleset_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/rulesets/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&ruleset_id.to_string()),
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
                operation_id: "get_zone_ruleset",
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

    ///Builder for [`Client::update_zone_ruleset`]
    ///
    ///[`Client::update_zone_ruleset`]: crate::Client::update_zone_ruleset
    #[derive(Debug, Clone)]
    pub struct UpdateZoneRuleset<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::RulesetsZoneId, String>,
        ruleset_id: Result<types::RulesetsRulesetId, String>,
        body: Result<types::builder::UpdateZoneRulesetBody, String>,
    }
    impl<'a> UpdateZoneRuleset<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                ruleset_id: Err("ruleset_id was not initialized".to_string()),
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

        pub fn ruleset_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RulesetsRulesetId>,
        {
            self.ruleset_id = value
                .try_into()
                .map_err(|_| "conversion to `RulesetsRulesetId` for ruleset_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::UpdateZoneRulesetBody>,
            <V as std::convert::TryInto<types::UpdateZoneRulesetBody>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `UpdateZoneRulesetBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::UpdateZoneRulesetBody,
            ) -> types::builder::UpdateZoneRulesetBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/zones/{zone_id}/rulesets/{ruleset_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                ruleset_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let ruleset_id = ruleset_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::UpdateZoneRulesetBody::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/rulesets/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&ruleset_id.to_string()),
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
                operation_id: "update_zone_ruleset",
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

    ///Builder for [`Client::delete_zone_ruleset`]
    ///
    ///[`Client::delete_zone_ruleset`]: crate::Client::delete_zone_ruleset
    #[derive(Debug, Clone)]
    pub struct DeleteZoneRuleset<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::RulesetsZoneId, String>,
        ruleset_id: Result<types::RulesetsRulesetId, String>,
    }
    impl<'a> DeleteZoneRuleset<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                ruleset_id: Err("ruleset_id was not initialized".to_string()),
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

        pub fn ruleset_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RulesetsRulesetId>,
        {
            self.ruleset_id = value
                .try_into()
                .map_err(|_| "conversion to `RulesetsRulesetId` for ruleset_id failed".to_string());
            self
        }

        ///Sends a `DELETE` request to `/zones/{zone_id}/rulesets/{ruleset_id}`
        pub async fn send(self) -> Result<ResponseValue<()>, Error<()>> {
            let Self {
                client,
                zone_id,
                ruleset_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let ruleset_id = ruleset_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/rulesets/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&ruleset_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client.client.delete(url).headers(header_map).build()?;
            let info = OperationInfo {
                operation_id: "delete_zone_ruleset",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                204u16 => Ok(ResponseValue::empty(response)),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
