use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::store_credentials`]
    ///
    ///[`Client::store_credentials`]: crate::Client::store_credentials
    #[derive(Debug, Clone)]
    pub struct StoreCredentials<'a> {
        client: &'a crate::Client,
        account_id: Result<types::R2DataCatalogAccountId, String>,
        bucket_name: Result<types::R2DataCatalogBucketName, String>,
        body: Result<types::builder::R2DataCatalogCatalogCredentialRequest, String>,
    }
    impl<'a> StoreCredentials<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                bucket_name: Err("bucket_name was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::R2DataCatalogAccountId>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `R2DataCatalogAccountId` for account_id failed".to_string()
            });
            self
        }

        pub fn bucket_name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::R2DataCatalogBucketName>,
        {
            self.bucket_name = value.try_into().map_err(|_| {
                "conversion to `R2DataCatalogBucketName` for bucket_name failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::R2DataCatalogCatalogCredentialRequest>,
            <V as std::convert::TryInto<types::R2DataCatalogCatalogCredentialRequest>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `R2DataCatalogCatalogCredentialRequest` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::R2DataCatalogCatalogCredentialRequest,
            )
                -> types::builder::R2DataCatalogCatalogCredentialRequest,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to
        /// `/accounts/{account_id}/r2-catalog/{bucket_name}/credential`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                bucket_name,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let bucket_name = bucket_name.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::R2DataCatalogCatalogCredentialRequest::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/r2-catalog/{}/credential",
                client.baseurl,
                encode_path(&account_id.to_string()),
                encode_path(&bucket_name.to_string()),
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
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "store_credentials",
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
