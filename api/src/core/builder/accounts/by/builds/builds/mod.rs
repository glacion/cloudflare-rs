use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_builds_by_version_ids`]
    ///
    ///[`Client::get_builds_by_version_ids`]: crate::Client::get_builds_by_version_ids
    #[derive(Debug, Clone)]
    pub struct GetBuildsByVersionIds<'a> {
        client: &'a crate::Client,
        account_id: Result<::std::string::String, String>,
        version_ids: Result<::std::string::String, String>,
    }
    impl<'a> GetBuildsByVersionIds<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                version_ids: Err("version_ids was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for account_id failed".to_string()
            });
            self
        }

        pub fn version_ids<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.version_ids = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for version_ids failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/builds/builds`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                version_ids,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let version_ids = version_ids.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/builds/builds",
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
                    "version_ids",
                    &version_ids,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_builds_by_version_ids",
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
