use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::magic_pcap_collection_get_pcap_request`]
    ///
    ///[`Client::magic_pcap_collection_get_pcap_request`]: crate::Client::magic_pcap_collection_get_pcap_request
    #[derive(Debug, Clone)]
    pub struct MagicPcapCollectionGetPcapRequest<'a> {
        client: &'a crate::Client,
        account_id: Result<types::MagicVisibilityPcapsIdentifier, String>,
        pcap_id: Result<types::MagicVisibilityPcapsIdentifier, String>,
    }
    impl<'a> MagicPcapCollectionGetPcapRequest<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                pcap_id: Err("pcap_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicVisibilityPcapsIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `MagicVisibilityPcapsIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn pcap_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::MagicVisibilityPcapsIdentifier>,
        {
            self.pcap_id = value.try_into().map_err(|_| {
                "conversion to `MagicVisibilityPcapsIdentifier` for pcap_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/pcaps/{pcap_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                pcap_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let pcap_id = pcap_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/pcaps/{}",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&pcap_id.to_string()),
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
                operation_id: "magic_pcap_collection_get_pcap_request",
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
