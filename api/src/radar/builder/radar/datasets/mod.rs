use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_reports_datasets`]
    ///
    ///[`Client::radar_get_reports_datasets`]: crate::Client::radar_get_reports_datasets
    #[derive(Debug, Clone)]
    pub struct RadarGetReportsDatasets<'a> {
        client: &'a crate::Client,
        dataset_type: Result<types::RadarGetReportsDatasetsDatasetType, String>,
        date: Result<::chrono::naive::NaiveDate, String>,
        format: Result<types::RadarGetReportsDatasetsFormat, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        offset: Result<u64, String>,
    }
    impl<'a> RadarGetReportsDatasets<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                dataset_type: Err("dataset_type was not initialized".to_string()),
                date: Err("date was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                offset: Err("offset was not initialized".to_string()),
            }
        }

        pub fn dataset_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetReportsDatasetsDatasetType>,
        {
            self.dataset_type = value.try_into().map_err(|_| {
                "conversion to `RadarGetReportsDatasetsDatasetType` for dataset_type failed"
                    .to_string()
            });
            self
        }

        pub fn date<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::naive::NaiveDate>,
        {
            self.date = value.try_into().map_err(|_| {
                "conversion to `:: chrono :: naive :: NaiveDate` for date failed".to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetReportsDatasetsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetReportsDatasetsFormat` for format failed".to_string()
            });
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

        pub fn offset<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<u64>,
        {
            self.offset = value
                .try_into()
                .map_err(|_| "conversion to `u64` for offset failed".to_string());
            self
        }

        ///Sends a `GET` request to `/radar/datasets`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                dataset_type,
                date,
                format,
                limit,
                offset,
            } = self;
            let dataset_type = dataset_type.map_err(Error::InvalidRequest)?;
            let date = date.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let offset = offset.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/datasets", client.baseurl,);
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
                    "datasetType",
                    &dataset_type,
                ))
                .query(&progenitor_client::QueryParam::new("date", &date))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("offset", &offset))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_reports_datasets",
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

mod by;
mod download;

pub use by::*;
pub use download::*;
