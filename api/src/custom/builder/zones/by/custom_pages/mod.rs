use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::custom_pages_for_a_zone_list_custom_pages`]
    ///
    ///[`Client::custom_pages_for_a_zone_list_custom_pages`]: crate::Client::custom_pages_for_a_zone_list_custom_pages
    #[derive(Debug, Clone)]
    pub struct CustomPagesForAZoneListCustomPages<'a> {
        client: &'a crate::Client,
        zone_identifier: Result<types::CustomPagesIdentifier, String>,
    }
    impl<'a> CustomPagesForAZoneListCustomPages<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_identifier: Err("zone_identifier was not initialized".to_string()),
            }
        }

        pub fn zone_identifier<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CustomPagesIdentifier>,
        {
            self.zone_identifier = value.try_into().map_err(|_| {
                "conversion to `CustomPagesIdentifier` for zone_identifier failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/zones/{zone_identifier}/custom_pages`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_identifier,
            } = self;
            let zone_identifier = zone_identifier.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/custom_pages",
                client.baseurl,
                encode_path(&zone_identifier.to_string()),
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
                operation_id: "custom_pages_for_a_zone_list_custom_pages",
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
