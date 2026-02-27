use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_reports_dataset_download`]
    ///
    ///[`Client::radar_get_reports_dataset_download`]: crate::Client::radar_get_reports_dataset_download
    #[derive(Debug, Clone)]
    pub struct RadarGetReportsDatasetDownload<'a> {
        client: &'a crate::Client,
        alias: Result<::std::string::String, String>,
    }
    impl<'a> RadarGetReportsDatasetDownload<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                alias: Err("alias was not initialized".to_string()),
            }
        }

        pub fn alias<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.alias = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for alias failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/datasets/{alias}`
        pub async fn send(self) -> Result<ResponseValue<ByteStream>, Error<()>> {
            let Self { client, alias } = self;
            let alias = alias.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/datasets/{}",
                client.baseurl,
                encode_path(&alias.to_string()),
            );
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client.client.get(url).headers(header_map).build()?;
            let info = OperationInfo {
                operation_id: "radar_get_reports_dataset_download",
            };
            client.pre(&mut request, &info).await?;
            let result = client.exec(request, &info).await;
            client.post(&result, &info).await?;
            let response = result?;
            match response.status().as_u16() {
                200u16 => Ok(ResponseValue::stream(response)),
                _ => Err(Error::UnexpectedResponse(response)),
            }
        }
    }
