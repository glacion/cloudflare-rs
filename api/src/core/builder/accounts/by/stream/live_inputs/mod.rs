use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::stream_live_inputs_list_live_inputs`]
    ///
    ///[`Client::stream_live_inputs_list_live_inputs`]: crate::Client::stream_live_inputs_list_live_inputs
    #[derive(Debug, Clone)]
    pub struct StreamLiveInputsListLiveInputs<'a> {
        client: &'a crate::Client,
        account_id: Result<types::StreamSchemasIdentifier, String>,
        include_counts: Result<types::StreamIncludeCounts, String>,
    }
    impl<'a> StreamLiveInputsListLiveInputs<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                include_counts: Err("include_counts was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::StreamSchemasIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `StreamSchemasIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn include_counts<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::StreamIncludeCounts>,
        {
            self.include_counts = value.try_into().map_err(|_| {
                "conversion to `StreamIncludeCounts` for include_counts failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/stream/live_inputs`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                include_counts,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let include_counts = include_counts.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/stream/live_inputs",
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
                    "include_counts",
                    &include_counts,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "stream_live_inputs_list_live_inputs",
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
