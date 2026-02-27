use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::load_balancer_monitors_list_monitors`]
    ///
    ///[`Client::load_balancer_monitors_list_monitors`]: crate::Client::load_balancer_monitors_list_monitors
    #[derive(Debug, Clone)]
    pub struct LoadBalancerMonitorsListMonitors<'a> {
        client: &'a crate::Client,
    }
    impl<'a> LoadBalancerMonitorsListMonitors<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self { client: client }
        }

        ///Sends a `GET` request to `/user/load_balancers/monitors`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client } = self;
            let url = format!("{}/user/load_balancers/monitors", client.baseurl,);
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
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "load_balancer_monitors_list_monitors",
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

    ///Builder for [`Client::load_balancer_monitors_create_monitor`]
    ///
    ///[`Client::load_balancer_monitors_create_monitor`]: crate::Client::load_balancer_monitors_create_monitor
    #[derive(Debug, Clone)]
    pub struct LoadBalancerMonitorsCreateMonitor<'a> {
        client: &'a crate::Client,
        body: Result<types::builder::LoadBalancingMonitorEditable, String>,
    }
    impl<'a> LoadBalancerMonitorsCreateMonitor<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::LoadBalancingMonitorEditable>,
            <V as std::convert::TryInto<types::LoadBalancingMonitorEditable>>::Error:
                std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `LoadBalancingMonitorEditable` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::LoadBalancingMonitorEditable,
            ) -> types::builder::LoadBalancingMonitorEditable,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/user/load_balancers/monitors`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self { client, body } = self;
            let body = body
                .and_then(|v| {
                    types::LoadBalancingMonitorEditable::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!("{}/user/load_balancers/monitors", client.baseurl,);
            let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
            header_map.append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(crate::Client::api_version()),
            );
            #[allow(unused_mut)]
            let mut request = client
                .client
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "load_balancer_monitors_create_monitor",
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
