use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::dns_analytics_table`]
    ///
    ///[`Client::dns_analytics_table`]: crate::Client::dns_analytics_table
    #[derive(Debug, Clone)]
    pub struct DnsAnalyticsTable<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::DnsAnalyticsIdentifier, String>,
        dimensions: Result<types::DnsAnalyticsDimensions, String>,
        filters: Result<types::DnsAnalyticsFilters, String>,
        limit: Result<types::DnsAnalyticsLimit, String>,
        metrics: Result<types::DnsAnalyticsMetrics, String>,
        since: Result<types::DnsAnalyticsSince, String>,
        sort: Result<types::DnsAnalyticsSort, String>,
        until: Result<types::DnsAnalyticsUntil, String>,
    }
    impl<'a> DnsAnalyticsTable<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                dimensions: Err("dimensions was not initialized".to_string()),
                filters: Err("filters was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                metrics: Err("metrics was not initialized".to_string()),
                since: Err("since was not initialized".to_string()),
                sort: Err("sort was not initialized".to_string()),
                until: Err("until was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsAnalyticsIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `DnsAnalyticsIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn dimensions<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsAnalyticsDimensions>,
        {
            self.dimensions = value.try_into().map_err(|_| {
                "conversion to `DnsAnalyticsDimensions` for dimensions failed".to_string()
            });
            self
        }

        pub fn filters<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsAnalyticsFilters>,
        {
            self.filters = value
                .try_into()
                .map_err(|_| "conversion to `DnsAnalyticsFilters` for filters failed".to_string());
            self
        }

        pub fn limit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsAnalyticsLimit>,
        {
            self.limit = value
                .try_into()
                .map_err(|_| "conversion to `DnsAnalyticsLimit` for limit failed".to_string());
            self
        }

        pub fn metrics<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsAnalyticsMetrics>,
        {
            self.metrics = value
                .try_into()
                .map_err(|_| "conversion to `DnsAnalyticsMetrics` for metrics failed".to_string());
            self
        }

        pub fn since<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsAnalyticsSince>,
        {
            self.since = value
                .try_into()
                .map_err(|_| "conversion to `DnsAnalyticsSince` for since failed".to_string());
            self
        }

        pub fn sort<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsAnalyticsSort>,
        {
            self.sort = value
                .try_into()
                .map_err(|_| "conversion to `DnsAnalyticsSort` for sort failed".to_string());
            self
        }

        pub fn until<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsAnalyticsUntil>,
        {
            self.until = value
                .try_into()
                .map_err(|_| "conversion to `DnsAnalyticsUntil` for until failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/dns_analytics/report`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                dimensions,
                filters,
                limit,
                metrics,
                since,
                sort,
                until,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let dimensions = dimensions.map_err(Error::InvalidRequest)?;
            let filters = filters.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let metrics = metrics.map_err(Error::InvalidRequest)?;
            let since = since.map_err(Error::InvalidRequest)?;
            let sort = sort.map_err(Error::InvalidRequest)?;
            let until = until.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/dns_analytics/report",
                client.baseurl,
                encode_path(&zone_id.to_string()),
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
                    "dimensions",
                    &dimensions,
                ))
                .query(&progenitor_client::QueryParam::new("filters", &filters))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("metrics", &metrics))
                .query(&progenitor_client::QueryParam::new("since", &since))
                .query(&progenitor_client::QueryParam::new("sort", &sort))
                .query(&progenitor_client::QueryParam::new("until", &until))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "dns_analytics_table",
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
