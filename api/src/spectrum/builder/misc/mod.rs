use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};


    ///Builder for [`Client::spectrum_analytics_by_time_get_analytics_by_time`]
    ///
    ///[`Client::spectrum_analytics_by_time_get_analytics_by_time`]: crate::Client::spectrum_analytics_by_time_get_analytics_by_time
    #[derive(Debug, Clone)]
    pub struct SpectrumAnalyticsByTimeGetAnalyticsByTime<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SpectrumAnalyticsIdentifier, String>,
        dimensions: Result<types::SpectrumAnalyticsDimensions, String>,
        filters: Result<types::SpectrumAnalyticsFilters, String>,
        metrics: Result<types::SpectrumAnalyticsMetrics, String>,
        since: Result<types::SpectrumAnalyticsSince, String>,
        sort: Result<types::SpectrumAnalyticsSort, String>,
        time_delta: Result<types::SpectrumAnalyticsByTimeGetAnalyticsByTimeTimeDelta, String>,
        until: Result<types::SpectrumAnalyticsUntil, String>,
    }
    impl<'a> SpectrumAnalyticsByTimeGetAnalyticsByTime<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                dimensions: Err("dimensions was not initialized".to_string()),
                filters: Err("filters was not initialized".to_string()),
                metrics: Err("metrics was not initialized".to_string()),
                since: Err("since was not initialized".to_string()),
                sort: Err("sort was not initialized".to_string()),
                time_delta: Err("time_delta was not initialized".to_string()),
                until: Err("until was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SpectrumAnalyticsIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn dimensions<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsDimensions>,
        {
            self.dimensions = value.try_into().map_err(|_| {
                "conversion to `SpectrumAnalyticsDimensions` for dimensions failed".to_string()
            });
            self
        }

        pub fn filters<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsFilters>,
        {
            self.filters = value.try_into().map_err(|_| {
                "conversion to `SpectrumAnalyticsFilters` for filters failed".to_string()
            });
            self
        }

        pub fn metrics<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsMetrics>,
        {
            self.metrics = value.try_into().map_err(|_| {
                "conversion to `SpectrumAnalyticsMetrics` for metrics failed".to_string()
            });
            self
        }

        pub fn since<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsSince>,
        {
            self.since = value
                .try_into()
                .map_err(|_| "conversion to `SpectrumAnalyticsSince` for since failed".to_string());
            self
        }

        pub fn sort<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsSort>,
        {
            self.sort = value
                .try_into()
                .map_err(|_| "conversion to `SpectrumAnalyticsSort` for sort failed".to_string());
            self
        }

        pub fn time_delta<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsByTimeGetAnalyticsByTimeTimeDelta>,
        {
            self . time_delta = value . try_into () . map_err (| _ | "conversion to `SpectrumAnalyticsByTimeGetAnalyticsByTimeTimeDelta` for time_delta failed" . to_string ()) ;
            self
        }

        pub fn until<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsUntil>,
        {
            self.until = value
                .try_into()
                .map_err(|_| "conversion to `SpectrumAnalyticsUntil` for until failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/spectrum/analytics/events/bytime`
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
                metrics,
                since,
                sort,
                time_delta,
                until,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let dimensions = dimensions.map_err(Error::InvalidRequest)?;
            let filters = filters.map_err(Error::InvalidRequest)?;
            let metrics = metrics.map_err(Error::InvalidRequest)?;
            let since = since.map_err(Error::InvalidRequest)?;
            let sort = sort.map_err(Error::InvalidRequest)?;
            let time_delta = time_delta.map_err(Error::InvalidRequest)?;
            let until = until.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/spectrum/analytics/events/bytime",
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
                .query(&progenitor_client::QueryParam::new("metrics", &metrics))
                .query(&progenitor_client::QueryParam::new("since", &since))
                .query(&progenitor_client::QueryParam::new("sort", &sort))
                .query(&progenitor_client::QueryParam::new(
                    "time_delta",
                    &time_delta,
                ))
                .query(&progenitor_client::QueryParam::new("until", &until))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "spectrum_analytics_by_time_get_analytics_by_time",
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

    ///Builder for [`Client::spectrum_analytics_summary_get_analytics_summary`]
    ///
    ///[`Client::spectrum_analytics_summary_get_analytics_summary`]: crate::Client::spectrum_analytics_summary_get_analytics_summary
    #[derive(Debug, Clone)]
    pub struct SpectrumAnalyticsSummaryGetAnalyticsSummary<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::SpectrumAnalyticsIdentifier, String>,
        dimensions: Result<types::SpectrumAnalyticsDimensions, String>,
        filters: Result<types::SpectrumAnalyticsFilters, String>,
        metrics: Result<types::SpectrumAnalyticsMetrics, String>,
        since: Result<types::SpectrumAnalyticsSince, String>,
        sort: Result<types::SpectrumAnalyticsSort, String>,
        until: Result<types::SpectrumAnalyticsUntil, String>,
    }
    impl<'a> SpectrumAnalyticsSummaryGetAnalyticsSummary<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                dimensions: Err("dimensions was not initialized".to_string()),
                filters: Err("filters was not initialized".to_string()),
                metrics: Err("metrics was not initialized".to_string()),
                since: Err("since was not initialized".to_string()),
                sort: Err("sort was not initialized".to_string()),
                until: Err("until was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `SpectrumAnalyticsIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn dimensions<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsDimensions>,
        {
            self.dimensions = value.try_into().map_err(|_| {
                "conversion to `SpectrumAnalyticsDimensions` for dimensions failed".to_string()
            });
            self
        }

        pub fn filters<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsFilters>,
        {
            self.filters = value.try_into().map_err(|_| {
                "conversion to `SpectrumAnalyticsFilters` for filters failed".to_string()
            });
            self
        }

        pub fn metrics<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsMetrics>,
        {
            self.metrics = value.try_into().map_err(|_| {
                "conversion to `SpectrumAnalyticsMetrics` for metrics failed".to_string()
            });
            self
        }

        pub fn since<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsSince>,
        {
            self.since = value
                .try_into()
                .map_err(|_| "conversion to `SpectrumAnalyticsSince` for since failed".to_string());
            self
        }

        pub fn sort<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsSort>,
        {
            self.sort = value
                .try_into()
                .map_err(|_| "conversion to `SpectrumAnalyticsSort` for sort failed".to_string());
            self
        }

        pub fn until<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::SpectrumAnalyticsUntil>,
        {
            self.until = value
                .try_into()
                .map_err(|_| "conversion to `SpectrumAnalyticsUntil` for until failed".to_string());
            self
        }

        ///Sends a `GET` request to
        /// `/zones/{zone_id}/spectrum/analytics/events/summary`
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
                metrics,
                since,
                sort,
                until,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let dimensions = dimensions.map_err(Error::InvalidRequest)?;
            let filters = filters.map_err(Error::InvalidRequest)?;
            let metrics = metrics.map_err(Error::InvalidRequest)?;
            let since = since.map_err(Error::InvalidRequest)?;
            let sort = sort.map_err(Error::InvalidRequest)?;
            let until = until.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/spectrum/analytics/events/summary",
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
                .query(&progenitor_client::QueryParam::new("metrics", &metrics))
                .query(&progenitor_client::QueryParam::new("since", &since))
                .query(&progenitor_client::QueryParam::new("sort", &sort))
                .query(&progenitor_client::QueryParam::new("until", &until))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "spectrum_analytics_summary_get_analytics_summary",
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
