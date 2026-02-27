use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::dex_endpoints_list_colos`]
    ///
    ///[`Client::dex_endpoints_list_colos`]: crate::Client::dex_endpoints_list_colos
    #[derive(Debug, Clone)]
    pub struct DexEndpointsListColos<'a> {
        client: &'a crate::Client,
        account_id: Result<types::DigitalExperienceMonitoringAccountIdentifier, String>,
        from: Result<::std::string::String, String>,
        sort_by: Result<types::DexEndpointsListColosSortBy, String>,
        to: Result<::std::string::String, String>,
    }
    impl<'a> DexEndpointsListColos<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                from: Err("from was not initialized".to_string()),
                sort_by: Err("sort_by was not initialized".to_string()),
                to: Err("to was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DigitalExperienceMonitoringAccountIdentifier>,
        {
            self . account_id = value . try_into () . map_err (| _ | "conversion to `DigitalExperienceMonitoringAccountIdentifier` for account_id failed" . to_string ()) ;
            self
        }

        pub fn from<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.from = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for from failed".to_string()
            });
            self
        }

        pub fn sort_by<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DexEndpointsListColosSortBy>,
        {
            self.sort_by = value.try_into().map_err(|_| {
                "conversion to `DexEndpointsListColosSortBy` for sort_by failed".to_string()
            });
            self
        }

        pub fn to<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.to = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for to failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/dex/colos`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                from,
                sort_by,
                to,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let from = from.map_err(Error::InvalidRequest)?;
            let sort_by = sort_by.map_err(Error::InvalidRequest)?;
            let to = to.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/dex/colos",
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
                .query(&progenitor_client::QueryParam::new("from", &from))
                .query(&progenitor_client::QueryParam::new("sortBy", &sort_by))
                .query(&progenitor_client::QueryParam::new("to", &to))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "dex_endpoints_list_colos",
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
