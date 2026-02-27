use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_dns_top_locations`]
    ///
    ///[`Client::radar_get_dns_top_locations`]: crate::Client::radar_get_dns_top_locations
    #[derive(Debug, Clone)]
    pub struct RadarGetDnsTopLocations<'a> {
        client: &'a crate::Client,
        asn: Result<::std::vec::Vec<::std::string::String>, String>,
        cache_hit: Result<::std::vec::Vec<bool>, String>,
        continent: Result<::std::vec::Vec<::std::string::String>, String>,
        date_end: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        date_range: Result<::std::vec::Vec<types::RadarGetDnsTopLocationsDateRangeItem>, String>,
        date_start: Result<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>, String>,
        dnssec: Result<::std::vec::Vec<types::RadarGetDnsTopLocationsDnssecItem>, String>,
        dnssec_aware:
            Result<::std::vec::Vec<types::RadarGetDnsTopLocationsDnssecAwareItem>, String>,
        dnssec_e2e: Result<::std::vec::Vec<bool>, String>,
        domain: Result<::std::vec::Vec<types::RadarGetDnsTopLocationsDomainItem>, String>,
        format: Result<types::RadarGetDnsTopLocationsFormat, String>,
        ip_version: Result<::std::vec::Vec<types::RadarGetDnsTopLocationsIpVersionItem>, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        location: Result<::std::vec::Vec<::std::string::String>, String>,
        matching_answer: Result<::std::vec::Vec<bool>, String>,
        name: Result<::std::vec::Vec<::std::string::String>, String>,
        nodata: Result<::std::vec::Vec<bool>, String>,
        protocol: Result<::std::vec::Vec<types::RadarGetDnsTopLocationsProtocolItem>, String>,
        query_type: Result<
            ::std::vec::Vec<::std::option::Option<types::RadarGetDnsTopLocationsQueryTypeItem>>,
            String,
        >,
        response_code:
            Result<::std::vec::Vec<types::RadarGetDnsTopLocationsResponseCodeItem>, String>,
        response_ttl:
            Result<::std::vec::Vec<types::RadarGetDnsTopLocationsResponseTtlItem>, String>,
        tld: Result<::std::vec::Vec<types::RadarGetDnsTopLocationsTldItem>, String>,
    }
    impl<'a> RadarGetDnsTopLocations<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                asn: Err("asn was not initialized".to_string()),
                cache_hit: Err("cache_hit was not initialized".to_string()),
                continent: Err("continent was not initialized".to_string()),
                date_end: Err("date_end was not initialized".to_string()),
                date_range: Err("date_range was not initialized".to_string()),
                date_start: Err("date_start was not initialized".to_string()),
                dnssec: Err("dnssec was not initialized".to_string()),
                dnssec_aware: Err("dnssec_aware was not initialized".to_string()),
                dnssec_e2e: Err("dnssec_e2e was not initialized".to_string()),
                domain: Err("domain was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                ip_version: Err("ip_version was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                matching_answer: Err("matching_answer was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                nodata: Err("nodata was not initialized".to_string()),
                protocol: Err("protocol was not initialized".to_string()),
                query_type: Err("query_type was not initialized".to_string()),
                response_code: Err("response_code was not initialized".to_string()),
                response_ttl: Err("response_ttl was not initialized".to_string()),
                tld: Err("tld was not initialized".to_string()),
            }
        }

        pub fn asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . asn = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for asn failed" . to_string ()) ;
            self
        }

        pub fn cache_hit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<bool>>,
        {
            self.cache_hit = value.try_into().map_err(|_| {
                "conversion to `:: std :: vec :: Vec < bool >` for cache_hit failed".to_string()
            });
            self
        }

        pub fn continent<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . continent = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for continent failed" . to_string ()) ;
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
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetDnsTopLocationsDateRangeItem>>,
        {
            self . date_range = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetDnsTopLocationsDateRangeItem >` for date_range failed" . to_string ()) ;
            self
        }

        pub fn date_start<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::chrono::DateTime<::chrono::offset::Utc>>>,
        {
            self . date_start = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: chrono :: DateTime < :: chrono :: offset :: Utc > >` for date_start failed" . to_string ()) ;
            self
        }

        pub fn dnssec<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetDnsTopLocationsDnssecItem>>,
        {
            self . dnssec = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetDnsTopLocationsDnssecItem >` for dnssec failed" . to_string ()) ;
            self
        }

        pub fn dnssec_aware<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetDnsTopLocationsDnssecAwareItem>,
            >,
        {
            self . dnssec_aware = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetDnsTopLocationsDnssecAwareItem >` for dnssec_aware failed" . to_string ()) ;
            self
        }

        pub fn dnssec_e2e<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<bool>>,
        {
            self.dnssec_e2e = value.try_into().map_err(|_| {
                "conversion to `:: std :: vec :: Vec < bool >` for dnssec_e2e failed".to_string()
            });
            self
        }

        pub fn domain<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetDnsTopLocationsDomainItem>>,
        {
            self . domain = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetDnsTopLocationsDomainItem >` for domain failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetDnsTopLocationsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetDnsTopLocationsFormat` for format failed".to_string()
            });
            self
        }

        pub fn ip_version<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetDnsTopLocationsIpVersionItem>>,
        {
            self . ip_version = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetDnsTopLocationsIpVersionItem >` for ip_version failed" . to_string ()) ;
            self
        }

        pub fn limit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::num::NonZeroU64>,
        {
            self.limit = value.try_into().map_err(|_| {
                "conversion to `:: std :: num :: NonZeroU64` for limit failed".to_string()
            });
            self
        }

        pub fn location<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . location = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for location failed" . to_string ()) ;
            self
        }

        pub fn matching_answer<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<bool>>,
        {
            self.matching_answer = value.try_into().map_err(|_| {
                "conversion to `:: std :: vec :: Vec < bool >` for matching_answer failed"
                    .to_string()
            });
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for name failed" . to_string ()) ;
            self
        }

        pub fn nodata<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<bool>>,
        {
            self.nodata = value.try_into().map_err(|_| {
                "conversion to `:: std :: vec :: Vec < bool >` for nodata failed".to_string()
            });
            self
        }

        pub fn protocol<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetDnsTopLocationsProtocolItem>>,
        {
            self . protocol = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetDnsTopLocationsProtocolItem >` for protocol failed" . to_string ()) ;
            self
        }

        pub fn query_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<::std::option::Option<types::RadarGetDnsTopLocationsQueryTypeItem>>,
            >,
        {
            self . query_type = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: option :: Option < RadarGetDnsTopLocationsQueryTypeItem > >` for query_type failed" . to_string ()) ;
            self
        }

        pub fn response_code<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetDnsTopLocationsResponseCodeItem>,
            >,
        {
            self . response_code = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetDnsTopLocationsResponseCodeItem >` for response_code failed" . to_string ()) ;
            self
        }

        pub fn response_ttl<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::RadarGetDnsTopLocationsResponseTtlItem>,
            >,
        {
            self . response_ttl = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetDnsTopLocationsResponseTtlItem >` for response_ttl failed" . to_string ()) ;
            self
        }

        pub fn tld<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<types::RadarGetDnsTopLocationsTldItem>>,
        {
            self . tld = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < RadarGetDnsTopLocationsTldItem >` for tld failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/radar/dns/top/locations`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                asn,
                cache_hit,
                continent,
                date_end,
                date_range,
                date_start,
                dnssec,
                dnssec_aware,
                dnssec_e2e,
                domain,
                format,
                ip_version,
                limit,
                location,
                matching_answer,
                name,
                nodata,
                protocol,
                query_type,
                response_code,
                response_ttl,
                tld,
            } = self;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let cache_hit = cache_hit.map_err(Error::InvalidRequest)?;
            let continent = continent.map_err(Error::InvalidRequest)?;
            let date_end = date_end.map_err(Error::InvalidRequest)?;
            let date_range = date_range.map_err(Error::InvalidRequest)?;
            let date_start = date_start.map_err(Error::InvalidRequest)?;
            let dnssec = dnssec.map_err(Error::InvalidRequest)?;
            let dnssec_aware = dnssec_aware.map_err(Error::InvalidRequest)?;
            let dnssec_e2e = dnssec_e2e.map_err(Error::InvalidRequest)?;
            let domain = domain.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let ip_version = ip_version.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let matching_answer = matching_answer.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let nodata = nodata.map_err(Error::InvalidRequest)?;
            let protocol = protocol.map_err(Error::InvalidRequest)?;
            let query_type = query_type.map_err(Error::InvalidRequest)?;
            let response_code = response_code.map_err(Error::InvalidRequest)?;
            let response_ttl = response_ttl.map_err(Error::InvalidRequest)?;
            let tld = tld.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/dns/top/locations", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("asn", &asn))
                .query(&progenitor_client::QueryParam::new("cacheHit", &cache_hit))
                .query(&progenitor_client::QueryParam::new("continent", &continent))
                .query(&progenitor_client::QueryParam::new("dateEnd", &date_end))
                .query(&progenitor_client::QueryParam::new(
                    "dateRange",
                    &date_range,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "dateStart",
                    &date_start,
                ))
                .query(&progenitor_client::QueryParam::new("dnssec", &dnssec))
                .query(&progenitor_client::QueryParam::new(
                    "dnssecAware",
                    &dnssec_aware,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "dnssecE2e",
                    &dnssec_e2e,
                ))
                .query(&progenitor_client::QueryParam::new("domain", &domain))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new(
                    "ipVersion",
                    &ip_version,
                ))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new(
                    "matchingAnswer",
                    &matching_answer,
                ))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new("nodata", &nodata))
                .query(&progenitor_client::QueryParam::new("protocol", &protocol))
                .query(&progenitor_client::QueryParam::new(
                    "queryType",
                    &query_type,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "responseCode",
                    &response_code,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "responseTtl",
                    &response_ttl,
                ))
                .query(&progenitor_client::QueryParam::new("tld", &tld))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_dns_top_locations",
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
