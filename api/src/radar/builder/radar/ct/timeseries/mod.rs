use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_ct_timeseries`]
    ///
    ///[`Client::radar_get_ct_timeseries`]: crate::Client::radar_get_ct_timeseries
    #[derive(Debug, Clone)]
    pub struct RadarGetCtTimeseries<'a> {
        client: &'a crate::Client,
        agg_interval: Result<types::RadarGetCtTimeseriesAggInterval, String>,
        ca: Result<::std::vec::Vec<::std::string::String>, String>,
        ca_owner: Result<::std::vec::Vec<::std::string::String>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<::std::vec::Vec<types::RadarGetCtTimeseriesDateRangeItem>, String>,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        duration: Result<::std::vec::Vec<types::RadarGetCtTimeseriesDurationItem>, String>,
        entry_type: Result<::std::vec::Vec<types::RadarGetCtTimeseriesEntryTypeItem>, String>,
        expiration_status:
            Result<::std::vec::Vec<types::RadarGetCtTimeseriesExpirationStatusItem>, String>,
        format: Result<types::RadarGetCtTimeseriesFormat, String>,
        has_ips: Result<::std::vec::Vec<bool>, String>,
        has_wildcards: Result<::std::vec::Vec<bool>, String>,
        log: Result<::std::vec::Vec<types::RadarGetCtTimeseriesLogItem>, String>,
        log_api: Result<::std::vec::Vec<types::RadarGetCtTimeseriesLogApiItem>, String>,
        log_operator: Result<::std::vec::Vec<types::RadarGetCtTimeseriesLogOperatorItem>, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        public_key_algorithm:
            Result<::std::vec::Vec<types::RadarGetCtTimeseriesPublicKeyAlgorithmItem>, String>,
        signature_algorithm:
            Result<::std::vec::Vec<types::RadarGetCtTimeseriesSignatureAlgorithmItem>, String>,
        tld: Result<::std::vec::Vec<types::RadarGetCtTimeseriesTldItem>, String>,
        unique_entries:
            Result<::std::vec::Vec<types::RadarGetCtTimeseriesUniqueEntriesItem>, String>,
        validation_level:
            Result<::std::vec::Vec<types::RadarGetCtTimeseriesValidationLevelItem>, String>,
    }
    impl<'a> RadarGetCtTimeseries<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                agg_interval: Err("agg_interval was not initialized".to_string()),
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
                log: Err("log was not initialized".to_string()),
                log_api: Err("log_api was not initialized".to_string()),
                log_operator: Err("log_operator was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                public_key_algorithm: Err("public_key_algorithm was not initialized".to_string()),
                signature_algorithm: Err("signature_algorithm was not initialized".to_string()),
                tld: Err("tld was not initialized".to_string()),
                unique_entries: Err("unique_entries was not initialized".to_string()),
                validation_level: Err("validation_level was not initialized".to_string()),
            }
        }

        pub fn agg_interval<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetCtTimeseriesAggInterval>,
        {
            self.agg_interval = value.try_into().map_err(|_| {
                "conversion to `RadarGetCtTimeseriesAggInterval` for agg_interval failed"
                    .to_string()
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
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtTimeseriesDateRangeItem>>,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesDateRangeItem >` for date_range failed" . to_string ()) ;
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
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtTimeseriesDurationItem>>,
        {
            self . duration = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesDurationItem >` for duration failed" . to_string ()) ;
            self
        }

        pub fn entry_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtTimeseriesEntryTypeItem>>,
        {
            self . entry_type = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesEntryTypeItem >` for entry_type failed" . to_string ()) ;
            self
        }

        pub fn expiration_status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetCtTimeseriesExpirationStatusItem>,
            >,
        {
            self . expiration_status = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesExpirationStatusItem >` for expiration_status failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetCtTimeseriesFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetCtTimeseriesFormat` for format failed".to_string()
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

        pub fn log<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtTimeseriesLogItem>>,
        {
            self . log = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesLogItem >` for log failed" . to_string ()) ;
            self
        }

        pub fn log_api<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtTimeseriesLogApiItem>>,
        {
            self . log_api = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesLogApiItem >` for log_api failed" . to_string ()) ;
            self
        }

        pub fn log_operator<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtTimeseriesLogOperatorItem>>,
        {
            self . log_operator = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesLogOperatorItem >` for log_operator failed" . to_string ()) ;
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for name failed" . to_string ()) ;
            self
        }

        pub fn public_key_algorithm<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetCtTimeseriesPublicKeyAlgorithmItem>,
            >,
        {
            self . public_key_algorithm = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesPublicKeyAlgorithmItem >` for public_key_algorithm failed" . to_string ()) ;
            self
        }

        pub fn signature_algorithm<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetCtTimeseriesSignatureAlgorithmItem>,
            >,
        {
            self . signature_algorithm = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesSignatureAlgorithmItem >` for signature_algorithm failed" . to_string ()) ;
            self
        }

        pub fn tld<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtTimeseriesTldItem>>,
        {
            self . tld = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesTldItem >` for tld failed" . to_string ()) ;
            self
        }

        pub fn unique_entries<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetCtTimeseriesUniqueEntriesItem>>,
        {
            self . unique_entries = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesUniqueEntriesItem >` for unique_entries failed" . to_string ()) ;
            self
        }

        pub fn validation_level<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetCtTimeseriesValidationLevelItem>,
            >,
        {
            self . validation_level = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetCtTimeseriesValidationLevelItem >` for validation_level failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/ct/timeseries`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                agg_interval,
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
                log,
                log_api,
                log_operator,
                name,
                public_key_algorithm,
                signature_algorithm,
                tld,
                unique_entries,
                validation_level,
            } = self;
            let agg_interval = agg_interval.map_err(Error::InvalidRequest)?;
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
            let log = log.map_err(Error::InvalidRequest)?;
            let log_api = log_api.map_err(Error::InvalidRequest)?;
            let log_operator = log_operator.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let public_key_algorithm = public_key_algorithm.map_err(Error::InvalidRequest)?;
            let signature_algorithm = signature_algorithm.map_err(Error::InvalidRequest)?;
            let tld = tld.map_err(Error::InvalidRequest)?;
            let unique_entries = unique_entries.map_err(Error::InvalidRequest)?;
            let validation_level = validation_level.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/ct/timeseries", client.baseurl,);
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
                    "aggInterval",
                    &agg_interval,
                ))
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
                .query(&progenitor_client::QueryParam::new("log", &log))
                .query(&progenitor_client::QueryParam::new("logApi", &log_api))
                .query(&progenitor_client::QueryParam::new(
                    "logOperator",
                    &log_operator,
                ))
                .query(&progenitor_client::QueryParam::new("name", &name))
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
                operation_id: "radar_get_ct_timeseries",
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
