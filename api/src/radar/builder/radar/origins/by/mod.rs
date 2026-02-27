use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_origin_details`]
    ///
    ///[`Client::radar_get_origin_details`]: crate::Client::radar_get_origin_details
    #[derive(Debug, Clone)]
    pub struct RadarGetOriginDetails<'a> {
        client: &'a crate::Client,
        slug: Result<types::RadarGetOriginDetailsSlug, String>,
        format: Result<types::RadarGetOriginDetailsFormat, String>,
    }
    impl<'a> RadarGetOriginDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                slug: Err("slug was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
            }
        }

        pub fn slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetOriginDetailsSlug>,
        {
            self.slug = value.try_into().map_err(|_| {
                "conversion to `RadarGetOriginDetailsSlug` for slug failed".to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetOriginDetailsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetOriginDetailsFormat` for format failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/origins/{slug}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                slug,
                format,
            } = self;
            let slug = slug.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/origins/{}",
                client.baseurl,
                encode_path(&slug.to_string()),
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
                operation_id: "radar_get_origin_details",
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
