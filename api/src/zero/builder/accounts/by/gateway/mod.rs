use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::zero_trust_accounts_create_zero_trust_account`]
    ///
    ///[`Client::zero_trust_accounts_create_zero_trust_account`]: crate::Client::zero_trust_accounts_create_zero_trust_account
    #[derive(Debug, Clone)]
    pub struct ZeroTrustAccountsCreateZeroTrustAccount<'a> {
        client: &'a crate::Client,
        account_id: Result<types::ZeroTrustGatewayIdentifier, String>,
    }
    impl<'a> ZeroTrustAccountsCreateZeroTrustAccount<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ZeroTrustGatewayIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `ZeroTrustGatewayIdentifier` for account_id failed".to_string()
            });
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/gateway`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, account_id } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/gateway",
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
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "zero_trust_accounts_create_zero_trust_account",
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

mod categories;
mod lists;
mod pacfiles;

pub use categories::*;
pub use lists::*;
pub use pacfiles::*;
