use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_zone_snippet`]
    ///
    ///[`Client::get_zone_snippet`]: crate::Client::get_zone_snippet
    #[derive(Debug, Clone)]
    pub struct GetZoneSnippet<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SnippetsZoneId, String>,
        snippet_name: Result<types::SnippetsSnippetName, String>,
    }
    impl<'a> GetZoneSnippet<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                snippet_name: Err("snippet_name was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SnippetsZoneId>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `SnippetsZoneId` for zone_id failed".to_string());
            self
        }

        pub fn snippet_name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SnippetsSnippetName>,
        {
            self.snippet_name = value.try_into().map_err(|_| {
                "conversion to `SnippetsSnippetName` for snippet_name failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/snippets/{snippet_name}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                snippet_name,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let snippet_name = snippet_name.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/snippets/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&snippet_name.to_string()),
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
                operation_id: "get_zone_snippet",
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

    ///Builder for [`Client::update_zone_snippet`]
    ///
    ///[`Client::update_zone_snippet`]: crate::Client::update_zone_snippet
    #[derive(Debug, Clone)]
    pub struct UpdateZoneSnippet<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SnippetsZoneId, String>,
        snippet_name: Result<types::SnippetsSnippetName, String>,
        body: Result<types::builder::Snippet, String>,
    }
    impl<'a> UpdateZoneSnippet<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                snippet_name: Err("snippet_name was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SnippetsZoneId>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `SnippetsZoneId` for zone_id failed".to_string());
            self
        }

        pub fn snippet_name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SnippetsSnippetName>,
        {
            self.snippet_name = value.try_into().map_err(|_| {
                "conversion to `SnippetsSnippetName` for snippet_name failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::Snippet>,
            <V as std::convert::TryInto<types::Snippet>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `Snippet` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(types::builder::Snippet) -> types::builder::Snippet,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/zones/{zone_id}/snippets/{snippet_name}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                snippet_name,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let snippet_name = snippet_name.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::Snippet::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/snippets/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&snippet_name.to_string()),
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
                operation_id: "update_zone_snippet",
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
