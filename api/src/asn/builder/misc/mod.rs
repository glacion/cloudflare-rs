use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::asn_intelligence_get_asn_subnets`]
    ///
    ///[`Client::asn_intelligence_get_asn_subnets`]: crate::Client::asn_intelligence_get_asn_subnets
    #[derive(Debug, Clone)]
    pub struct AsnIntelligenceGetAsnSubnets<'a> {
        client: &'a crate::Client,
        account_id: Result<types::IntelIdentifier, String>,
        asn: Result<types::IntelAsn, String>,
    }
    impl<'a> AsnIntelligenceGetAsnSubnets<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                asn: Err("asn was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::IntelIdentifier>,
        {
            self.account_id = value
                .try_into()
                .map_err(|_| "conversion to `IntelIdentifier` for account_id failed".to_string());
            self
        }

        pub fn asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::IntelAsn>,
        {
            self.asn = value
                .try_into()
                .map_err(|_| "conversion to `IntelAsn` for asn failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/accounts/{account_id}/intel/asn/{asn}/subnets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                asn,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/intel/asn/{}/subnets",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&asn.to_string()),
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
                operation_id: "asn_intelligence_get_asn_subnets",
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
