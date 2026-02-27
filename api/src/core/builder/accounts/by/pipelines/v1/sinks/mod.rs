use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_v4_accounts_by_account_id_pipelines_v1_sinks`]
    ///
    ///[`Client::get_v4_accounts_by_account_id_pipelines_v1_sinks`]: crate::Client::get_v4_accounts_by_account_id_pipelines_v1_sinks
    #[derive(Debug, Clone)]
    pub struct GetV4AccountsByAccountIdPipelinesV1Sinks<'a> {
        client: &'a crate::Client,
        account_id: Result<types::CloudflarePipelinesWorkersPipelinesAccountId, String>,
        page: Result<f64, String>,
        per_page: Result<f64, String>,
        pipeline_id: Result<::std::string::String, String>,
    }
    impl<'a> GetV4AccountsByAccountIdPipelinesV1Sinks<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                pipeline_id: Err("pipeline_id was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::CloudflarePipelinesWorkersPipelinesAccountId>,
        {
            self . account_id = value . try_into () . map_err (| _ | "conversion to `CloudflarePipelinesWorkersPipelinesAccountId` for account_id failed" . to_string ()) ;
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

        pub fn pipeline_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.pipeline_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for pipeline_id failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/pipelines/v1/sinks`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                page,
                per_page,
                pipeline_id,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let pipeline_id = pipeline_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/pipelines/v1/sinks",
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
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new(
                    "pipeline_id",
                    &pipeline_id,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_v4_accounts_by_account_id_pipelines_v1_sinks",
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
