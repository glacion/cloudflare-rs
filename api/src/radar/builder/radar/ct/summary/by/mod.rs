use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_ct_summary`]
    ///
    ///[`Client::radar_get_ct_summary`]: crate::Client::radar_get_ct_summary
    #[derive(Debug, Clone)]
    pub struct RadarGetCtSummary<'a> {
        client: &'a crate::Client,
        dimension: Result<types::RadarGetCtSummaryDimension, String>,
        ca: Result<::std::vec::Vec<::std::string::String>, String>,
        ca_owner: Result<::std::vec::Vec<::std::string::String>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<::std::vec::Vec<types::RadarGetCtSummaryDateRangeItem>, String>,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        duration: Result<::std::vec::Vec<types::RadarGetCtSummaryDurationItem>, String>,
        entry_type: Result<::std::vec::Vec<types::RadarGetCtSummaryEntryTypeItem>, String>,
        expiration_status:
            Result<::std::vec::Vec<types::RadarGetCtSummaryExpirationStatusItem>, String>,
        format: Result<types::RadarGetCtSummaryFormat, String>,
        has_ips: Result<::std::vec::Vec<bool>, String>,
        has_wildcards: Result<::std::vec::Vec<bool>, String>,
        limit_per_group: Result<i64, String>,
        log: Result<::std::vec::Vec<types::RadarGetCtSummaryLogItem>, String>,
        log_api: Result<::std::vec::Vec<types::RadarGetCtSummaryLogApiItem>, String>,
        log_operator: Result<::std::vec::Vec<types::RadarGetCtSummaryLogOperatorItem>, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        normalization: Result<types::RadarGetCtSummaryNormalization, String>,
        public_key_algorithm:
            Result<::std::vec::Vec<types::RadarGetCtSummaryPublicKeyAlgorithmItem>, String>,
        signature_algorithm:
            Result<::std::vec::Vec<types::RadarGetCtSummarySignatureAlgorithmItem>, String>,
        tld: Result<::std::vec::Vec<types::RadarGetCtSummaryTldItem>, String>,
        unique_entries: Result<::std::vec::Vec<types::RadarGetCtSummaryUniqueEntriesItem>, String>,
        validation_level:
            Result<::std::vec::Vec<types::RadarGetCtSummaryValidationLevelItem>, String>,
    }
    impl<'a> RadarGetCtSummary<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                dimension: Err("dimension was not initialized".to_string()),
                ca: Err("ca was not initialized".to_string()),
                ca_owner: Err("ca_owner was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                duration: Err("duration was not initialized".to_string()),
                entry_type: Err("entry_type was not initialized".to_string()),
                expiration_status: Err("expiration_status was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                has_ips: Err("has_ips was not initialized".to_string()),
                has_wildcards: Err("has_wildcards was not initialized".to_string()),
                limit_per_group: Err("limit_per_group was not initialized".to_string()),
                log: Err("log was not initialized".to_string()),
                log_api: Err("log_api was not initialized".to_string()),
                log_operator: Err("log_operator was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                normalization: Err("normalization was not initialized".to_string()),
                public_key_algorithm: Err("public_key_algorithm was not initialized".to_string()),
                signature_algorithm: Err("signature_algorithm was not initialized".to_string()),
                tld: Err("tld was not initialized".to_string()),
                unique_entries: Err("unique_entries was not initialized".to_string()),
                validation_level: Err("validation_level was not initialized".to_string()),
            }
        }

        pub fn dimension<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetCtSummaryDimension>,
        {
            self.dimension = value.try_into().map_err(|_| {
                "conversion to `RadarGetCtSummaryDimension` for dimension failed".to_string()
            });
            self
        }

        pub fn ca<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . ca = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for ca failed" . to_string ()) ;
            self
        }

        pub fn ca_owner<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . ca_owner = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for ca_owner failed" . to_string ()) ;
            self
        }

        pub fn date_end<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>>,
        {
            self . date_end = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: chrono :: DateTime < :: chrono :: offset :: Utc > >` for date_end failed" . to_string ()) ;
            self
        }

        pub fn date_range<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtSummaryDateRangeItem>>,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryDateRangeItem >` for date_range failed" . to_string ()) ;
            self
        }

        pub fn date_start<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>>,
        {
            self . date_start = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: chrono :: DateTime < :: chrono :: offset :: Utc > >` for date_start failed" . to_string ()) ;
            self
        }

        pub fn duration<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtSummaryDurationItem>>,
        {
            self . duration = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryDurationItem >` for duration failed" . to_string ()) ;
            self
        }

        pub fn entry_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtSummaryEntryTypeItem>>,
        {
            self . entry_type = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryEntryTypeItem >` for entry_type failed" . to_string ()) ;
            self
        }

        pub fn expiration_status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtSummaryExpirationStatusItem>>,
        {
            self . expiration_status = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryExpirationStatusItem >` for expiration_status failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetCtSummaryFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetCtSummaryFormat` for format failed".to_string()
            });
            self
        }

        pub fn has_ips<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<bool>>,
        {
            self.has_ips = value.try_into().map_err(|_| {
                "conversion to `:: std :: vec :: Vec < bool >` for has_ips failed".to_string()
            });
            self
        }

        pub fn has_wildcards<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<bool>>,
        {
            self.has_wildcards = value.try_into().map_err(|_| {
                "conversion to `:: std :: vec :: Vec < bool >` for has_wildcards failed".to_string()
            });
            self
        }

        pub fn limit_per_group<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.limit_per_group = value
                .try_into()
                .map_err(|_| "conversion to `i64` for limit_per_group failed".to_string());
            self
        }

        pub fn log<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtSummaryLogItem>>,
        {
            self . log = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryLogItem >` for log failed" . to_string ()) ;
            self
        }

        pub fn log_api<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtSummaryLogApiItem>>,
        {
            self . log_api = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryLogApiItem >` for log_api failed" . to_string ()) ;
            self
        }

        pub fn log_operator<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtSummaryLogOperatorItem>>,
        {
            self . log_operator = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryLogOperatorItem >` for log_operator failed" . to_string ()) ;
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for name failed" . to_string ()) ;
            self
        }

        pub fn normalization<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetCtSummaryNormalization>,
        {
            self.normalization = value.try_into().map_err(|_| {
                "conversion to `RadarGetCtSummaryNormalization` for normalization failed"
                    .to_string()
            });
            self
        }

        pub fn public_key_algorithm<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetCtSummaryPublicKeyAlgorithmItem>,
            >,
        {
            self . public_key_algorithm = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryPublicKeyAlgorithmItem >` for public_key_algorithm failed" . to_string ()) ;
            self
        }

        pub fn signature_algorithm<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetCtSummarySignatureAlgorithmItem>,
            >,
        {
            self . signature_algorithm = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummarySignatureAlgorithmItem >` for signature_algorithm failed" . to_string ()) ;
            self
        }

        pub fn tld<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtSummaryTldItem>>,
        {
            self . tld = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryTldItem >` for tld failed" . to_string ()) ;
            self
        }

        pub fn unique_entries<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtSummaryUniqueEntriesItem>>,
        {
            self . unique_entries = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryUniqueEntriesItem >` for unique_entries failed" . to_string ()) ;
            self
        }

        pub fn validation_level<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtSummaryValidationLevelItem>>,
        {
            self . validation_level = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtSummaryValidationLevelItem >` for validation_level failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/ct/summary/{dimension}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                dimension,
                ca,
                ca_owner,
                date_end,
                date_range,
                date_start,
                duration,
                entry_type,
                expiration_status,
                format,
                has_ips,
                has_wildcards,
                limit_per_group,
                log,
                log_api,
                log_operator,
                name,
                normalization,
                public_key_algorithm,
                signature_algorithm,
                tld,
                unique_entries,
                validation_level,
            } = self;
            let dimension = dimension.map_err(Error::InvalidRequest)?;
            let ca = ca.map_err(Error::InvalidRequest)?;
            let ca_owner = ca_owner.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let duration = duration.map_err(Error::InvalidRequest)?;
            let entry_type = entry_type.map_err(Error::InvalidRequest)?;
            let expiration_status = expiration_status.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let has_ips = has_ips.map_err(Error::InvalidRequest)?;
            let has_wildcards = has_wildcards.map_err(Error::InvalidRequest)?;
            let limit_per_group = limit_per_group.map_err(Error::InvalidRequest)?;
            let log = log.map_err(Error::InvalidRequest)?;
            let log_api = log_api.map_err(Error::InvalidRequest)?;
            let log_operator = log_operator.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let normalization = normalization.map_err(Error::InvalidRequest)?;
            let public_key_algorithm = public_key_algorithm.map_err(Error::InvalidRequest)?;
            let signature_algorithm = signature_algorithm.map_err(Error::InvalidRequest)?;
            let tld = tld.map_err(Error::InvalidRequest)?;
            let unique_entries = unique_entries.map_err(Error::InvalidRequest)?;
            let validation_level = validation_level.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/ct/summary/{}",
                client.baseurl,
                encode_path(&dimension.to_string()),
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
                .query(&progenitor_client::QueryParam::new("ca", &ca))
                .query(&progenitor_client::QueryParam::new("caOwner", &ca_owner))
                .query(&progenitor_client::QueryParam::new("dateEnd", &date_end))
                .query(&progenitor_client::QueryParam::new(
                    "dateRange",
                    &date_range,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "dateStart",
                    &date_start,
                ))
                .query(&progenitor_client::QueryParam::new("duration", &duration))
                .query(&progenitor_client::QueryParam::new(
                    "entryType",
                    &entry_type,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "expirationStatus",
                    &expiration_status,
                ))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("hasIps", &has_ips))
                .query(&progenitor_client::QueryParam::new(
                    "hasWildcards",
                    &has_wildcards,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "limitPerGroup",
                    &limit_per_group,
                ))
                .query(&progenitor_client::QueryParam::new("log", &log))
                .query(&progenitor_client::QueryParam::new("logApi", &log_api))
                .query(&progenitor_client::QueryParam::new(
                    "logOperator",
                    &log_operator,
                ))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new(
                    "normalization",
                    &normalization,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "publicKeyAlgorithm",
                    &public_key_algorithm,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "signatureAlgorithm",
                    &signature_algorithm,
                ))
                .query(&progenitor_client::QueryParam::new("tld", &tld))
                .query(&progenitor_client::QueryParam::new(
                    "uniqueEntries",
                    &unique_entries,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "validationLevel",
                    &validation_level,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_ct_summary",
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
