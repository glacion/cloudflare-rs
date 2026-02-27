use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_bot_details`]
    ///
    ///[`Client::radar_get_bot_details`]: crate::Client::radar_get_bot_details
    #[derive(Debug, Clone)]
    pub struct RadarGetBotDetails<'a> {
        client: &'a crate::Client,
        bot_slug: Result<types::RadarGetBotDetailsBotSlug, String>,
        format: Result<types::RadarGetBotDetailsFormat, String>,
    }
    impl<'a> RadarGetBotDetails<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                bot_slug: Err("bot_slug was not initialized".to_string()),
                format: Err("format was not initialized".to_string()),
            }
        }

        pub fn bot_slug<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBotDetailsBotSlug>,
        {
            self.bot_slug = value.try_into().map_err(|_| {
                "conversion to `RadarGetBotDetailsBotSlug` for bot_slug failed".to_string()
            });
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBotDetailsFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetBotDetailsFormat` for format failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/radar/bots/{bot_slug}`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                bot_slug,
                format,
            } = self;
            let bot_slug = bot_slug.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/radar/bots/{}",
                client.baseurl,
                encode_path(&bot_slug.to_string()),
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
                operation_id: "radar_get_bot_details",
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
