use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_entities_locations`]
    ///
    ///[`Client::radar_get_entities_locations`]: crate::Client::radar_get_entities_locations
    #[derive(Debug, Clone)]
    pub struct RadarGetEntitiesLocations<'a> {
        client: &'a crate::Client,
        continent: Result<types::RadarGetEntitiesLocationsContinent, String>,
        format: Result<types::RadarGetEntitiesLocationsFormat, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        location: Result<::std::string::String, String>,
        offset: Result<u64, String>,
        region: Result<types::RadarGetEntitiesLocationsRegion, String>,
        subregion: Result<types::RadarGetEntitiesLocationsSubregion, String>,
    }
    impl<'a> RadarGetEntitiesLocations<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                continent: Err("continent was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                location: Err("location was not initialized".to_string()),
                offset: Err("offset was not initialized".to_string()),
                region: Err("region was not initialized".to_string()),
                subregion: Err("subregion was not initialized".to_string()),
            }
        }

        pub fn continent<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesLocationsContinent>,
        {
            self.continent = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesLocationsContinent` for continent failed"
                    .to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesLocationsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesLocationsFormat` for format failed".to_string()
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

        pub fn location<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.location = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for location failed".to_string()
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

        pub fn region<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesLocationsRegion>,
        {
            self.region = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesLocationsRegion` for region failed".to_string()
            });
            self
        }

        pub fn subregion<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesLocationsSubregion>,
        {
            self.subregion = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesLocationsSubregion` for subregion failed"
                    .to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/entities/locations`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                continent,
                format,
                limit,
                location,
                offset,
                region,
                subregion,
            } = self;
            let continent = continent.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let location = location.map_err(Error::InvalidRequest)?;
            let offset = offset.map_err(Error::InvalidRequest)?;
            let region = region.map_err(Error::InvalidRequest)?;
            let subregion = subregion.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/entities/locations", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("continent", &continent))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("location", &location))
                .query(&progenitor_client::QueryParam::new("offset", &offset))
                .query(&progenitor_client::QueryParam::new("region", &region))
                .query(&progenitor_client::QueryParam::new("subregion", &subregion))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_entities_locations",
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

pub use by::*;
