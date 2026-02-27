use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_geolocation_details`]
    ///
    ///[`Client::radar_get_geolocation_details`]: crate::Client::radar_get_geolocation_details
    #[derive(Debug, Clone)]
    pub struct RadarGetGeolocationDetails<'a> {
        client: &'a crate::Client,
        geo_id: Result<types::RadarGetGeolocationDetailsGeoId, String>,
        format: Result<types::RadarGetGeolocationDetailsFormat, String>,
    }
    impl<'a> RadarGetGeolocationDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                geo_id: Err("geo_id was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
            }
        }

        pub fn geo_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetGeolocationDetailsGeoId>,
        {
            self.geo_id = value.try_into().map_err(|_| {
                "conversion to `RadarGetGeolocationDetailsGeoId` for geo_id failed".to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetGeolocationDetailsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetGeolocationDetailsFormat` for format failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/geolocations/{geo_id}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                geo_id,
                format,
            } = self;
            let geo_id = geo_id.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/geolocations/{}",
                client.baseurl,
                encode_path(&geo_id.to_string()),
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
                .query(&progenitor_client::QueryParam::new("format", &format))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_geolocation_details",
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
