use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_zones_zone_id_logpush_jobs_job_id`]
    ///
    ///[`Client::get_zones_zone_id_logpush_jobs_job_id`]: crate::Client::get_zones_zone_id_logpush_jobs_job_id
    #[derive(Debug, Clone)]
    pub struct GetZonesZoneIdLogpushJobsJobId<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::LogpushIdentifier, String>,
        job_id: Result<types::LogpushId, String>,
    }
    impl<'a> GetZonesZoneIdLogpushJobsJobId<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                job_id: Err("job_id was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogpushIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `LogpushIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn job_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogpushId>,
        {
            self.job_id = value
                .try_into()
                .map_err(|_| "conversion to `LogpushId` for job_id failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/logpush/jobs/{job_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                job_id,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let job_id = job_id.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/logpush/jobs/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&job_id.to_string()),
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
                operation_id: "get_zones_zone_id_logpush_jobs_job_id",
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

    ///Builder for [`Client::put_zones_zone_id_logpush_jobs_job_id`]
    ///
    ///[`Client::put_zones_zone_id_logpush_jobs_job_id`]: crate::Client::put_zones_zone_id_logpush_jobs_job_id
    #[derive(Debug, Clone)]
    pub struct PutZonesZoneIdLogpushJobsJobId<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::LogpushIdentifier, String>,
        job_id: Result<types::LogpushId, String>,
        body: Result<types::builder::PutZonesZoneIdLogpushJobsJobIdBody, String>,
    }
    impl<'a> PutZonesZoneIdLogpushJobsJobId<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                job_id: Err("job_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogpushIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `LogpushIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn job_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogpushId>,
        {
            self.job_id = value
                .try_into()
                .map_err(|_| "conversion to `LogpushId` for job_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::PutZonesZoneIdLogpushJobsJobIdBody>,
            <V as std::convert::TryInto<types::PutZonesZoneIdLogpushJobsJobIdBody>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `PutZonesZoneIdLogpushJobsJobIdBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::PutZonesZoneIdLogpushJobsJobIdBody,
            ) -> types::builder::PutZonesZoneIdLogpushJobsJobIdBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `PUT` request to `/zones/{zone_id}/logpush/jobs/{job_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                job_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let job_id = job_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::PutZonesZoneIdLogpushJobsJobIdBody::try_from(v)
                        .map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/logpush/jobs/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&job_id.to_string()),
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
                operation_id: "put_zones_zone_id_logpush_jobs_job_id",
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

    ///Builder for [`Client::delete_zones_zone_id_logpush_jobs_job_id`]
    ///
    ///[`Client::delete_zones_zone_id_logpush_jobs_job_id`]: crate::Client::delete_zones_zone_id_logpush_jobs_job_id
    #[derive(Debug, Clone)]
    pub struct DeleteZonesZoneIdLogpushJobsJobId<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::LogpushIdentifier, String>,
        job_id: Result<types::LogpushId, String>,
        body: Result<::serde_json::Map<::std::string::String, ::serde_json::Value>, String>,
    }
    impl<'a> DeleteZonesZoneIdLogpushJobsJobId<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                job_id: Err("job_id was not initialized".to_string()),
                body: Err("body was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogpushIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `LogpushIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn job_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LogpushId>,
        {
            self.job_id = value
                .try_into()
                .map_err(|_| "conversion to `LogpushId` for job_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        {
            self . body = value . try_into () . map_err (| _ | "conversion to `:: serde_json :: Map < :: std :: string :: String , :: serde_json :: Value >` for body failed" . to_string ()) ;
            self
        }

        ///Sends a `DELETE` request to `/zones/{zone_id}/logpush/jobs/{job_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                job_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let job_id = job_id.map_err(Error::InvalidRequest)?;
            let body = body.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/logpush/jobs/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&job_id.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .delete(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "delete_zones_zone_id_logpush_jobs_job_id",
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
