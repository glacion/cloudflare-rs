use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_slot`]
    ///
    ///[`Client::get_slot`]: crate::Client::get_slot
    #[derive(Debug, Clone)]
    pub struct GetSlot<'a> {
        client: &'a crate::Client,
        account_id: Result<types::NscAccountTag, String>,
        slot: Result<::uuid::Uuid, String>,
    }
    impl<'a> GetSlot<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                slot: Err("slot was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::NscAccountTag>,
        {
            self.account_id = value
                .try_into()
                .map_err(|_| "conversion to `NscAccountTag` for account_id failed".to_string());
            self
        }

        pub fn slot<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::uuid::Uuid>,
        {
            self.slot = value
                .try_into()
                .map_err(|_| "conversion to `:: uuid :: Uuid` for slot failed".to_string());
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/cni/slots/{slot}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                slot,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let slot = slot.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/cni/slots/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&slot.to_string()),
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
                operation_id: "get_slot",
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
