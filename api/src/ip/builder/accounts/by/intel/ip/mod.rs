use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::ip_intelligence_get_ip_overview`]
    ///
    ///[`Client::ip_intelligence_get_ip_overview`]: crate::Client::ip_intelligence_get_ip_overview
    #[derive(Debug, Clone)]
    pub struct IpIntelligenceGetIpOverview<'a> {
        client: &'a crate::Client,
        account_id: Result<types::IntelIdentifier, String>,
        ipv4: Result<::std::string::String, String>,
        ipv6: Result<::std::string::String, String>,
    }
    impl<'a> IpIntelligenceGetIpOverview<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                ipv4: Err("ipv4 was not initialized".to_string()),
                ipv6: Err("ipv6 was not initialized".to_string()),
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

        pub fn ipv4<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.ipv4 = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for ipv4 failed".to_string()
            });
            self
        }

        pub fn ipv6<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.ipv6 = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for ipv6 failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/intel/ip`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                ipv4,
                ipv6,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let ipv4 = ipv4.map_err(Error::InvalidRequest)?;
            let ipv6 = ipv6.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/intel/ip",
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
                .query(&progenitor_client::QueryParam::new("ipv4", &ipv4))
                .query(&progenitor_client::QueryParam::new("ipv6", &ipv6))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "ip_intelligence_get_ip_overview",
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
