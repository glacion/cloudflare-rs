use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_entities_location_by_alpha2`]
    ///
    ///[`Client::radar_get_entities_location_by_alpha2`]: crate::Client::radar_get_entities_location_by_alpha2
    #[derive(Debug, Clone)]
    pub struct RadarGetEntitiesLocationByAlpha2<'a> {
        client: &'a crate::Client,
        location: Result<types::RadarGetEntitiesLocationByAlpha2Location, String>,
        format: Result<types::RadarGetEntitiesLocationByAlpha2Format, String>,
    }
    impl<'a> RadarGetEntitiesLocationByAlpha2<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                location: Err("location was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
            }
        }

        pub fn location<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesLocationByAlpha2Location>,
        {
            self.location = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesLocationByAlpha2Location` for location failed"
                    .to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesLocationByAlpha2Format>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesLocationByAlpha2Format` for format failed"
                    .to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/entities/locations/{location}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                location,
                format,
            } = self;
            let location = location.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/entities/locations/{}",
                client.baseurl,
                encode_path(&location.to_string()),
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
                operation_id: "radar_get_entities_location_by_alpha2",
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
