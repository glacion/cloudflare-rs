use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_entities_asn_by_id`]
    ///
    ///[`Client::radar_get_entities_asn_by_id`]: crate::Client::radar_get_entities_asn_by_id
    #[derive(Debug, Clone)]
    pub struct RadarGetEntitiesAsnById<'a> {
        client: &'a crate::Client,
        asn: Result<i64, String>,
        format: Result<types::RadarGetEntitiesAsnByIdFormat, String>,
    }
    impl<'a> RadarGetEntitiesAsnById<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                asn: Err("asn was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
            }
        }

        pub fn asn<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i64>,
        {
            self.asn = value
                .try_into()
                .map_err(|_| "conversion to `i64` for asn failed".to_string());
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesAsnByIdFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesAsnByIdFormat` for format failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/entities/asns/{asn}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                asn,
                format,
            } = self;
            let asn = asn.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/entities/asns/{}",
                client.baseurl,
                encode_path(&asn.to_string()),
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
                operation_id: "radar_get_entities_asn_by_id",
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

mod as_set;
mod rel;

pub use as_set::*;
pub use rel::*;
