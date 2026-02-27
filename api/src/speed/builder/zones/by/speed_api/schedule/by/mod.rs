use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::speed_get_scheduled_test`]
    ///
    ///[`Client::speed_get_scheduled_test`]: crate::Client::speed_get_scheduled_test
    #[derive(Debug, Clone)]
    pub struct SpeedGetScheduledTest<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::ObservatoryIdentifier, String>,
        url: Result<types::ObservatoryUrl, String>,
        region: Result<types::ObservatoryRegion, String>,
    }
    impl<'a> SpeedGetScheduledTest<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                url: Err("url was not initialized".to_string()),
                region: Err("region was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ObservatoryIdentifier>,
        {
            self.zone_id = value.try_into().map_err(|_| {
                "conversion to `ObservatoryIdentifier` for zone_id failed".to_string()
            });
            self
        }

        pub fn url<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ObservatoryUrl>,
        {
            self.url = value
                .try_into()
                .map_err(|_| "conversion to `ObservatoryUrl` for url failed".to_string());
            self
        }

        pub fn region<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::ObservatoryRegion>,
        {
            self.region = value
                .try_into()
                .map_err(|_| "conversion to `ObservatoryRegion` for region failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/speed_api/schedule/{url}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                url,
                region,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let url = url.map_err(Error::InvalidRequest)?;
            let region = region.map_err(Error::InvalidRequest)?;
            let _url = format!(
                "{}/zones/{}/speed_api/schedule/{}",
                client.baseurl,
                encode_path(&zone_id.to_string()),
                encode_path(&url.to_string()),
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
                .query(&progenitor_client::QueryParam::new("region", &region))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "speed_get_scheduled_test",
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
