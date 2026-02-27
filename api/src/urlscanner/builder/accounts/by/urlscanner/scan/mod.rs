use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::urlscanner_search_scans`]
    ///
    ///[`Client::urlscanner_search_scans`]: crate::Client::urlscanner_search_scans
    #[derive(Debug, Clone)]
    pub struct UrlscannerSearchScans<'a> {
        client: &'a crate::Client,
        account_id: Result<::std::string::String, String>,
        account_scans: Result<bool, String>,
        date_end: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        date_start: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        hash: Result<::std::string::String, String>,
        hostname: Result<::std::string::String, String>,
        ip: Result<::std::string::String, String>,
        is_malicious: Result<bool, String>,
        limit: Result<i64, String>,
        next_cursor: Result<::std::string::String, String>,
        page_asn: Result<::std::string::String, String>,
        page_hostname: Result<::std::string::String, String>,
        page_ip: Result<::std::string::String, String>,
        page_path: Result<::std::string::String, String>,
        page_url: Result<::std::string::String, String>,
        path: Result<::std::string::String, String>,
        scan_id: Result<::uuid::Uuid, String>,
        url: Result<::std::string::String, String>,
    }
    impl<'a> UrlscannerSearchScans<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                account_scans: Err("account_scans was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                hash: Err("hash was not initialized".to_string()),
                hostname: Err("hostname was not initialized".to_string()),
                ip: Err("ip was not initialized".to_string()),
                is_malicious: Err("is_malicious was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                next_cursor: Err("next_cursor was not initialized".to_string()),
                page_asn: Err("page_asn was not initialized".to_string()),
                page_hostname: Err("page_hostname was not initialized".to_string()),
                page_ip: Err("page_ip was not initialized".to_string()),
                page_path: Err("page_path was not initialized".to_string()),
                page_url: Err("page_url was not initialized".to_string()),
                path: Err("path was not initialized".to_string()),
                scan_id: Err("scan_id was not initialized".to_string()),
                url: Err("url was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for account_id failed".to_string()
            });
            self
        }

        pub fn account_scans<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.account_scans = value
                .try_into()
                .map_err(|_| "conversion to `bool` for account_scans failed".to_string());
            self
        }

        pub fn date_end<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
        {
            self . date_end = value . try_into () . map_err (| _ | "conversion to `:: chrono :: DateTime < :: chrono :: offset :: Utc >` for date_end failed" . to_string ()) ;
            self
        }

        pub fn date_start<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
        {
            self . date_start = value . try_into () . map_err (| _ | "conversion to `:: chrono :: DateTime < :: chrono :: offset :: Utc >` for date_start failed" . to_string ()) ;
            self
        }

        pub fn hash<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.hash = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for hash failed".to_string()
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

        pub fn ip<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.ip = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for ip failed".to_string()
            });
            self
        }

        pub fn is_malicious<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.is_malicious = value
                .try_into()
                .map_err(|_| "conversion to `bool` for is_malicious failed".to_string());
            self
        }

        pub fn limit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.limit = value
                .try_into()
                .map_err(|_| "conversion to `i64` for limit failed".to_string());
            self
        }

        pub fn next_cursor<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.next_cursor = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for next_cursor failed".to_string()
            });
            self
        }

        pub fn page_asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.page_asn = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for page_asn failed".to_string()
            });
            self
        }

        pub fn page_hostname<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.page_hostname = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for page_hostname failed".to_string()
            });
            self
        }

        pub fn page_ip<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.page_ip = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for page_ip failed".to_string()
            });
            self
        }

        pub fn page_path<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.page_path = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for page_path failed".to_string()
            });
            self
        }

        pub fn page_url<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.page_url = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for page_url failed".to_string()
            });
            self
        }

        pub fn path<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.path = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for path failed".to_string()
            });
            self
        }

        pub fn scan_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::uuid::Uuid>,
        {
            self.scan_id = value
                .try_into()
                .map_err(|_| "conversion to `:: uuid :: Uuid` for scan_id failed".to_string());
            self
        }

        pub fn url<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.url = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for url failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/urlscanner/scan`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                account_scans,
                date_end,
                date_start,
                hash,
                hostname,
                ip,
                is_malicious,
                limit,
                next_cursor,
                page_asn,
                page_hostname,
                page_ip,
                page_path,
                page_url,
                path,
                scan_id,
                url,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let account_scans = account_scans.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let hash = hash.map_err(Error::InvalidRequest)?;
            let hostname = hostname.map_err(Error::InvalidRequest)?;
            let ip = ip.map_err(Error::InvalidRequest)?;
            let is_malicious = is_malicious.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let next_cursor = next_cursor.map_err(Error::InvalidRequest)?;
            let page_asn = page_asn.map_err(Error::InvalidRequest)?;
            let page_hostname = page_hostname.map_err(Error::InvalidRequest)?;
            let page_ip = page_ip.map_err(Error::InvalidRequest)?;
            let page_path = page_path.map_err(Error::InvalidRequest)?;
            let page_url = page_url.map_err(Error::InvalidRequest)?;
            let path = path.map_err(Error::InvalidRequest)?;
            let scan_id = scan_id.map_err(Error::InvalidRequest)?;
            let url = url.map_err(Error::InvalidRequest)?;
            let _url = format!(
                "{}/accounts/{}/urlscanner/scan",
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
                .get(_url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .query(&progenitor_client::QueryParam::new(
                    "account_scans",
                    &account_scans,
                ))
                .query(&progenitor_client::QueryParam::new("date_end", &date_end))
                .query(&progenitor_client::QueryParam::new(
                    "date_start",
                    &date_start,
                ))
                .query(&progenitor_client::QueryParam::new("hash", &hash))
                .query(&progenitor_client::QueryParam::new("hostname", &hostname))
                .query(&progenitor_client::QueryParam::new("ip", &ip))
                .query(&progenitor_client::QueryParam::new(
                    "is_malicious",
                    &is_malicious,
                ))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new(
                    "next_cursor",
                    &next_cursor,
                ))
                .query(&progenitor_client::QueryParam::new("page_asn", &page_asn))
                .query(&progenitor_client::QueryParam::new(
                    "page_hostname",
                    &page_hostname,
                ))
                .query(&progenitor_client::QueryParam::new("page_ip", &page_ip))
                .query(&progenitor_client::QueryParam::new("page_path", &page_path))
                .query(&progenitor_client::QueryParam::new("page_url", &page_url))
                .query(&progenitor_client::QueryParam::new("path", &path))
                .query(&progenitor_client::QueryParam::new("scan_id", &scan_id))
                .query(&progenitor_client::QueryParam::new("url", &url))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "urlscanner_search_scans",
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

    ///Builder for [`Client::urlscanner_create_scan`]
    ///
    ///[`Client::urlscanner_create_scan`]: crate::Client::urlscanner_create_scan
    #[derive(Debug, Clone)]
    pub struct UrlscannerCreateScan<'a> {
        client: &'a crate::Client,
        account_id: Result<::std::string::String, String>,
        body: Result<types::builder::UrlscannerCreateScanBody, String>,
    }
    impl<'a> UrlscannerCreateScan<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for account_id failed".to_string()
            });
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::UrlscannerCreateScanBody>,
            <V as std::convert::TryInto<types::UrlscannerCreateScanBody>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `UrlscannerCreateScanBody` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::UrlscannerCreateScanBody,
            ) -> types::builder::UrlscannerCreateScanBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/urlscanner/scan`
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
                    types::UrlscannerCreateScanBody::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/urlscanner/scan",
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
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "urlscanner_create_scan",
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
