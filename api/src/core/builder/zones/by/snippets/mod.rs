use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::list_zone_snippets`]
    ///
    ///[`Client::list_zone_snippets`]: crate::Client::list_zone_snippets
    #[derive(Debug, Clone)]
    pub struct ListZoneSnippets<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SnippetsZoneId, String>,
        page: Result<types::SnippetsPage, String>,
        per_page: Result<types::SnippetsPerPage, String>,
    }
    impl<'a> ListZoneSnippets<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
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

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SnippetsPage>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `SnippetsPage` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SnippetsPerPage>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `SnippetsPerPage` for per_page failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/snippets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                page,
                per_page,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/snippets",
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
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "list_zone_snippets",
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
mod snippet_rules;

pub use by::*;
pub use snippet_rules::*;
