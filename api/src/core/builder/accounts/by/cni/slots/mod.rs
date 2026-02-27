use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::list_slots`]
    ///
    ///[`Client::list_slots`]: crate::Client::list_slots
    #[derive(Debug, Clone)]
    pub struct ListSlots<'a> {
        client: &'a crate::Client,
        account_id: Result<types::NscAccountTag, String>,
        address_contains: Result<Option<::std::string::String>, String>,
        cursor: Result<Option<i32>, String>,
        limit: Result<Option<u64>, String>,
        occupied: Result<Option<bool>, String>,
        site: Result<Option<::std::string::String>, String>,
        speed: Result<Option<::std::string::String>, String>,
    }
    impl<'a> ListSlots<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                address_contains: Ok(None),
                cursor: Ok(None),
                limit: Ok(None),
                occupied: Ok(None),
                site: Ok(None),
                speed: Ok(None),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::NscAccountTag>,
        {
            self.account_id = value
                .try_into()
                .map_err(|_| "conversion to `NscAccountTag` for account_id failed".to_string());
            self
        }

        pub fn address_contains<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.address_contains = value.try_into().map(Some).map_err(|_| {
                "conversion to `:: std :: string :: String` for address_contains failed".to_string()
            });
            self
        }

        pub fn cursor<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<i32>,
        {
            self.cursor = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `i32` for cursor failed".to_string());
            self
        }

        pub fn limit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<u64>,
        {
            self.limit = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `u64` for limit failed".to_string());
            self
        }

        pub fn occupied<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<bool>,
        {
            self.occupied = value
                .try_into()
                .map(Some)
                .map_err(|_| "conversion to `bool` for occupied failed".to_string());
            self
        }

        pub fn site<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.site = value.try_into().map(Some).map_err(|_| {
                "conversion to `:: std :: string :: String` for site failed".to_string()
            });
            self
        }

        pub fn speed<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.speed = value.try_into().map(Some).map_err(|_| {
                "conversion to `:: std :: string :: String` for speed failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/cni/slots`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                address_contains,
                cursor,
                limit,
                occupied,
                site,
                speed,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let address_contains = address_contains.map_err(Error::InvalidRequest)?;
            let cursor = cursor.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let occupied = occupied.map_err(Error::InvalidRequest)?;
            let site = site.map_err(Error::InvalidRequest)?;
            let speed = speed.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/cni/slots",
                client.baseurl,
                encode_path(&account_id.to_string()),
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
                .query(&progenitor_client::QueryParam::new(
                    "address_contains",
                    &address_contains,
                ))
                .query(&progenitor_client::QueryParam::new("cursor", &cursor))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new("occupied", &occupied))
                .query(&progenitor_client::QueryParam::new("site", &site))
                .query(&progenitor_client::QueryParam::new("speed", &speed))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "list_slots",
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
