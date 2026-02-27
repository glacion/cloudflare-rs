use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::purge_build_cache`]
    ///
    ///[`Client::purge_build_cache`]: crate::Client::purge_build_cache
    #[derive(Debug, Clone)]
    pub struct PurgeBuildCache<'a> {
        client: &'a crate::Client,
        account_id: Result<::std::string::String, String>,
        trigger_uuid: Result<::uuid::Uuid, String>,
    }
    impl<'a> PurgeBuildCache<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                trigger_uuid: Err("trigger_uuid was not initialized".to_string()),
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

        pub fn trigger_uuid<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::uuid::Uuid>,
        {
            self.trigger_uuid = value
                .try_into()
                .map_err(|_| "conversion to `:: uuid :: Uuid` for trigger_uuid failed".to_string());
            self
        }

        ///Sends a `POST` request to
        /// `/accounts/{account_id}/builds/triggers/{trigger_uuid}/
        /// purge_build_cache`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                trigger_uuid,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let trigger_uuid = trigger_uuid.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/builds/triggers/{}/purge_build_cache",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&trigger_uuid.to_string()),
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
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "purge_build_cache",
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
