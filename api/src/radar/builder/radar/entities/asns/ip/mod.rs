use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::radar_get_entities_asn_by_ip`]
    ///
    ///[`Client::radar_get_entities_asn_by_ip`]: crate::Client::radar_get_entities_asn_by_ip
    #[derive(Debug, Clone)]
    pub struct RadarGetEntitiesAsnByIp<'a> {
        client: &'a crate::Client,
        format: Result<types::RadarGetEntitiesAsnByIpFormat, String>,
        ip: Result<::std::net::IpAddr, String>,
    }
    impl<'a> RadarGetEntitiesAsnByIp<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                format: Err("format was not initialized".to_string()),
                ip: Err("ip was not initialized".to_string()),
            }
        }

        pub fn format<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::RadarGetEntitiesAsnByIpFormat>,
        {
            self.format = value.try_into().map_err(|_| {
                "conversion to `RadarGetEntitiesAsnByIpFormat` for format failed".to_string()
            });
            self
        }

        pub fn ip<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::net::IpAddr>,
        {
            self.ip = value
                .try_into()
                .map_err(|_| "conversion to `:: std :: net :: IpAddr` for ip failed".to_string());
            self
        }

        ///Sends a `GET` request to `/radar/entities/asns/ip`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, format, ip } = self;
            let format = format.map_err(Error::InvalidRequest)?;
            let ip = ip.map_err(Error::InvalidRequest)?;
            let url = format!("{}/radar/entities/asns/ip", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("ip", &ip))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "radar_get_entities_asn_by_ip",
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
