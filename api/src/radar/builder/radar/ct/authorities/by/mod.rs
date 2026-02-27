use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_certificate_authority_details`]
    ///
    ///[`Client::radar_get_certificate_authority_details`]: crate::Client::radar_get_certificate_authority_details
    #[derive(Debug, Clone)]
    pub struct RadarGetCertificateAuthorityDetails<'a> {
        client: &'a crate::Client,
        ca_slug: Result<types::RadarGetCertificateAuthorityDetailsCaSlug, String>,
        format: Result<types::RadarGetCertificateAuthorityDetailsFormat, String>,
    }
    impl<'a> RadarGetCertificateAuthorityDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                ca_slug: Err("ca_slug was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
            }
        }

        pub fn ca_slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetCertificateAuthorityDetailsCaSlug>,
        {
            self.ca_slug = value.try_into().map_err(|_| {
                "conversion to `RadarGetCertificateAuthorityDetailsCaSlug` for ca_slug failed"
                    .to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetCertificateAuthorityDetailsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetCertificateAuthorityDetailsFormat` for format failed"
                    .to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/ct/authorities/{ca_slug}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                ca_slug,
                format,
            } = self;
            let ca_slug = ca_slug.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/ct/authorities/{}",
                client.baseurl,
                encode_path(&ca_slug.to_string()),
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
                operation_id: "radar_get_certificate_authority_details",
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
