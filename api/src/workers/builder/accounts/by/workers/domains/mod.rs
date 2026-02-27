use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::worker_domain_list_domains`]
    ///
    ///[`Client::worker_domain_list_domains`]: crate::Client::worker_domain_list_domains
    #[derive(Debug, Clone)]
    pub struct WorkerDomainListDomains<'a> {
        client: &'a crate::Client,
        account_id: Result<types::WorkersAccountIdentifier, String>,
        environment: Result<::std::string::String, String>,
        hostname: Result<::std::string::String, String>,
        service: Result<types::WorkersSchemasService, String>,
        zone_id: Result<types::WorkersZoneIdentifier, String>,
        zone_name: Result<types::WorkersZoneName, String>,
    }
    impl<'a> WorkerDomainListDomains<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                environment: Err("environment was not initialized".to_string()),
                hostname: Err("hostname was not initialized".to_string()),
                service: Err("service was not initialized".to_string()),
                zone_id: Err("zone_id was not initialized".to_string()),
                zone_name: Err("zone_name was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WorkersAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `WorkersAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn environment<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.environment = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for environment failed".to_string()
            });
            self
        }

        pub fn hostname<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.hostname = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for hostname failed".to_string()
            });
            self
        }

        pub fn service<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WorkersSchemasService>,
        {
            self.service = value.try_into().map_err(|_| {
                "conversion to `WorkersSchemasService` for service failed".to_string()
            });
            self
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WorkersZoneIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `WorkersZoneIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn zone_name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WorkersZoneName>,
        {
            self.zone_name = value
                .try_into()
                .map_err(|_| "conversion to `WorkersZoneName` for zone_name failed".to_string());
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/workers/domains`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                environment,
                hostname,
                service,
                zone_id,
                zone_name,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let environment = environment.map_err(Error::InvalidRequest)?;
            let hostname = hostname.map_err(Error::InvalidRequest)?;
            let service = service.map_err(Error::InvalidRequest)?;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let zone_name = zone_name.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/workers/domains",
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
                .query(&progenitor_client::QueryParam::new(
                    "environment",
                    &environment,
                ))
                .query(&progenitor_client::QueryParam::new("hostname", &hostname))
                .query(&progenitor_client::QueryParam::new("service", &service))
                .query(&progenitor_client::QueryParam::new("zone_id", &zone_id))
                .query(&progenitor_client::QueryParam::new("zone_name", &zone_name))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "worker_domain_list_domains",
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

    ///Builder for [`Client::worker_domain_attach_to_domain`]
    ///
    ///[`Client::worker_domain_attach_to_domain`]: crate::Client::worker_domain_attach_to_domain
    #[derive(Debug, Clone)]
    pub struct WorkerDomainAttachToDomain<'a> {
        client: &'a crate::Client,
        account_id: Result<types::WorkersAccountIdentifier, String>,
        body: Result<types::builder::WorkerDomainAttachToDomainBody, String>,
    }
    impl<'a> WorkerDomainAttachToDomain<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WorkersAccountIdentifier>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `WorkersAccountIdentifier` for account_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::WorkerDomainAttachToDomainBody>,
            <V as std::convert::TryInto<types::WorkerDomainAttachToDomainBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `WorkerDomainAttachToDomainBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::WorkerDomainAttachToDomainBody,
            ) -> types::builder::WorkerDomainAttachToDomainBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/accounts/{account_id}/workers/domains`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::WorkerDomainAttachToDomainBody::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/workers/domains",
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
                .put(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "worker_domain_attach_to_domain",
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
