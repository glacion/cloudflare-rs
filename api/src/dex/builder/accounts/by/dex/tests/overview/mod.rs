use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::dex_endpoints_list_tests_overview`]
    ///
    ///[`Client::dex_endpoints_list_tests_overview`]: crate::Client::dex_endpoints_list_tests_overview
    #[derive(Debug, Clone)]
    pub struct DexEndpointsListTestsOverview<'a> {
        client: &'a crate::Client,
        account_id: Result<types::DigitalExperienceMonitoringAccountIdentifier, String>,
        colo: Result<::std::string::String, String>,
        device_id: Result<::std::vec::Vec<::std::string::String>, String>,
        kind: Result<types::DexEndpointsListTestsOverviewKind, String>,
        page: Result<f64, String>,
        per_page: Result<f64, String>,
        test_name: Result<::std::string::String, String>,
    }
    impl<'a> DexEndpointsListTestsOverview<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                colo: Err("colo was not initialized".to_string()),
                device_id: Err("device_id was not initialized".to_string()),
                kind: Err("kind was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                test_name: Err("test_name was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DigitalExperienceMonitoringAccountIdentifier>,
        {
            self . account_id = value . try_into () . map_err (| _ | "conversion to `DigitalExperienceMonitoringAccountIdentifier` for account_id failed" . to_string ()) ;
            self
        }

        pub fn colo<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.colo = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for colo failed".to_string()
            });
            self
        }

        pub fn device_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . device_id = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for device_id failed" . to_string ()) ;
            self
        }

        pub fn kind<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DexEndpointsListTestsOverviewKind>,
        {
            self.kind = value.try_into().map_err(|_| {
                "conversion to `DexEndpointsListTestsOverviewKind` for kind failed".to_string()
            });
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `f64` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `f64` for per_page failed".to_string());
            self
        }

        pub fn test_name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.test_name = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for test_name failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/dex/tests/overview`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                colo,
                device_id,
                kind,
                page,
                per_page,
                test_name,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let colo = colo.map_err(Error::InvalidRequest)?;
            let device_id = device_id.map_err(Error::InvalidRequest)?;
            let kind = kind.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let test_name = test_name.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/dex/tests/overview",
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
                .query(&progenitor_client::QueryParam::new("colo", &colo))
                .query(&progenitor_client::QueryParam::new("deviceId", &device_id))
                .query(&progenitor_client::QueryParam::new("kind", &kind))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("testName", &test_name))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "dex_endpoints_list_tests_overview",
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
