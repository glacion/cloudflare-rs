use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::whois_record_get_whois_record`]
    ///
    ///[`Client::whois_record_get_whois_record`]: crate::Client::whois_record_get_whois_record
    #[derive(Debug, Clone)]
    pub struct WhoisRecordGetWhoisRecord<'a> {
        client: &'a crate::Client,
        account_id: Result<types::CloudforceOneWhoisIdentifier, String>,
        domain: Result<::std::string::String, String>,
    }
    impl<'a> WhoisRecordGetWhoisRecord<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                domain: Err("domain was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CloudforceOneWhoisIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `CloudforceOneWhoisIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn domain<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.domain = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for domain failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/intel/whois`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                domain,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let domain = domain.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/intel/whois",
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
                .query(&progenitor_client::QueryParam::new("domain", &domain))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "whois_record_get_whois_record",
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
