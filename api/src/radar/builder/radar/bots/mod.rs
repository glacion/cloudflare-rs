use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_bots`]
    ///
    ///[`Client::radar_get_bots`]: crate::Client::radar_get_bots
    #[derive(Debug, Clone)]
    pub struct RadarGetBots<'a> {
        client: &'a crate::Client,
        bot_category: Result<types::RadarGetBotsBotCategory, String>,
        bot_operator: Result<types::RadarGetBotsBotOperator, String>,
        bot_verification_status: Result<types::RadarGetBotsBotVerificationStatus, String>,
        format: Result<types::RadarGetBotsFormat, String>,
        kind: Result<types::RadarGetBotsKind, String>,
        limit: Result<::std::num::NonZeroU64, String>,
        offset: Result<u64, String>,
    }
    impl<'a> RadarGetBots<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                bot_category: Err("bot_category was not initialized".to_string()),
                bot_operator: Err("bot_operator was not initialized".to_string()),
                bot_verification_status: Err(
                    "bot_verification_status was not initialized".to_string()
                ),
                format: Err("format was not initialized".to_string()),
                kind: Err("kind was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                offset: Err("offset was not initialized".to_string()),
            }
        }

        pub fn bot_category<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBotsBotCategory>,
        {
            self.bot_category = value.try_into().map_err(|_| {
                "conversion to `RadarGetBotsBotCategory` for bot_category failed".to_string()
            });
            self
        }

        pub fn bot_operator<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBotsBotOperator>,
        {
            self.bot_operator = value.try_into().map_err(|_| {
                "conversion to `RadarGetBotsBotOperator` for bot_operator failed".to_string()
            });
            self
        }

        pub fn bot_verification_status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBotsBotVerificationStatus>,
        {
            self . bot_verification_status = value . try_into () . map_err (| _ | "conversion to `RadarGetBotsBotVerificationStatus` for bot_verification_status failed" . to_string ()) ;
            self
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBotsFormat>,
        {
            self.format = value
                .try_into()
                .map_err(|_| "conversion to `RadarGetBotsFormat` for format failed".to_string());
            self
        }

        pub fn kind<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetBotsKind>,
        {
            self.kind = value
                .try_into()
                .map_err(|_| "conversion to `RadarGetBotsKind` for kind failed".to_string());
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

        ///Sends a `GET` request to `/radar/bots`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                bot_category,
                bot_operator,
                bot_verification_status,
                format,
                kind,
                limit,
                offset,
            } = self;
            let bot_category = bot_category.map_err(Error::InvalidRequest)?;
            let bot_operator = bot_operator.map_err(Error::InvalidRequest)?;
            let bot_verification_status = bot_verification_status.map_err(Error::InvalidRequest)?;
            let format = format.map_err(Error::InvalidRequest)?;
            let kind = kind.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let offset = offset.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/bots", client.baseurl,);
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
                    "botCategory",
                    &bot_category,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "botOperator",
                    &bot_operator,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "botVerificationStatus",
                    &bot_verification_status,
                ))
                .query(&progenitor_client::QueryParam::new("format", &format))
                .query(&progenitor_client::QueryParam::new("kind", &kind))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("offset", &offset))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_bots",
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
mod crawlers;
mod summary;
mod timeseries;
mod timeseries_groups;

pub use by::*;
pub use crawlers::*;
pub use summary::*;
pub use timeseries::*;
pub use timeseries_groups::*;
