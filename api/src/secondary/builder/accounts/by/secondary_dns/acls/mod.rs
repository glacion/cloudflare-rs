use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::secondary_dns_acl_list_ac_ls`]
    ///
    ///[`Client::secondary_dns_acl_list_ac_ls`]: crate::Client::secondary_dns_acl_list_ac_ls
    #[derive(Debug, Clone)]
    pub struct SecondaryDnsAclListAcLs<'a> {
        client: &'a crate::Client,
        account_id: Result<types::SecondaryDnsAccountIdentifier, String>,
    }
    impl<'a> SecondaryDnsAclListAcLs<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SecondaryDnsAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `SecondaryDnsAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/secondary_dns/acls`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, account_id } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/secondary_dns/acls",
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
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "secondary_dns_acl_list_ac_ls",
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
