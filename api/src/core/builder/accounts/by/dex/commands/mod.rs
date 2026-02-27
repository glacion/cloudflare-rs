use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::get_commands`]
    ///
    ///[`Client::get_commands`]: crate::Client::get_commands
    #[derive(Debug, Clone)]
    pub struct GetCommands<'a> {
        client: &'a crate::Client,
        account_id: Result<types::DigitalExperienceMonitoringAccountIdentifier, String>,
        command_type: Result<::std::string::String, String>,
        device_id: Result<::std::string::String, String>,
        from: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        page: Result<f64, String>,
        per_page: Result<f64, String>,
        status: Result<types::GetCommandsStatus, String>,
        to: Result<::chrono::DateTime<::chrono::offset::Utc>, String>,
        user_email: Result<::std::string::String, String>,
    }
    impl<'a> GetCommands<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                command_type: Err("command_type was not initialized".to_string()),
                device_id: Err("device_id was not initialized".to_string()),
                from: Err("from was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                status: Err("status was not initialized".to_string()),
                to: Err("to was not initialized".to_string()),
                user_email: Err("user_email was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DigitalExperienceMonitoringAccountIdentifier>,
        {
            self . account_id = value . try_into () . map_err (| _ | "conversion to `DigitalExperienceMonitoringAccountIdentifier` for account_id failed" . to_string ()) ;
            self
        }

        pub fn command_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.command_type = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for command_type failed".to_string()
            });
            self
        }

        pub fn device_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.device_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for device_id failed".to_string()
            });
            self
        }

        pub fn from<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
        {
            self . from = value . try_into () . map_err (| _ | "conversion to `:: chrono :: DateTime < :: chrono :: offset :: Utc >` for from failed" . to_string ()) ;
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `f64` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `f64` for per_page failed".to_string());
            self
        }

        pub fn status<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::GetCommandsStatus>,
        {
            self.status = value
                .try_into()
                .map_err(|_| "conversion to `GetCommandsStatus` for status failed".to_string());
            self
        }

        pub fn to<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
        {
            self . to = value . try_into () . map_err (| _ | "conversion to `:: chrono :: DateTime < :: chrono :: offset :: Utc >` for to failed" . to_string ()) ;
            self
        }

        pub fn user_email<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.user_email = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for user_email failed".to_string()
            });
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/dex/commands`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                command_type,
                device_id,
                from,
                page,
                per_page,
                status,
                to,
                user_email,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let command_type = command_type.map_err(Error::InvalidRequest)?;
            let device_id = device_id.map_err(Error::InvalidRequest)?;
            let from = from.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let status = status.map_err(Error::InvalidRequest)?;
            let to = to.map_err(Error::InvalidRequest)?;
            let user_email = user_email.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/dex/commands",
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
                    "command_type",
                    &command_type,
                ))
                .query(&progenitor_client::QueryParam::new("device_id", &device_id))
                .query(&progenitor_client::QueryParam::new("from", &from))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("status", &status))
                .query(&progenitor_client::QueryParam::new("to", &to))
                .query(&progenitor_client::QueryParam::new(
                    "user_email",
                    &user_email,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "get_commands",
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

    ///Builder for [`Client::post_commands`]
    ///
    ///[`Client::post_commands`]: crate::Client::post_commands
    #[derive(Debug, Clone)]
    pub struct PostCommands<'a> {
        client: &'a crate::Client,
        account_id: Result<types::DigitalExperienceMonitoringAccountIdentifier, String>,
        body: Result<types::builder::PostCommandsBody, String>,
    }
    impl<'a> PostCommands<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DigitalExperienceMonitoringAccountIdentifier>,
        {
            self . account_id = value . try_into () . map_err (| _ | "conversion to `DigitalExperienceMonitoringAccountIdentifier` for account_id failed" . to_string ()) ;
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::PostCommandsBody>,
            <V as std::convert::TryInto<types::PostCommandsBody>>::Error: std::fmt::Display,
        {
            self.body = value
                .try_into()
                .map(From::from)
                .map_err(|s| format!("conversion to `PostCommandsBody` for body failed: {}", s));
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::PostCommandsBody,
            ) -> types::builder::PostCommandsBody,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/accounts/{account_id}/dex/commands`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                body,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| types::PostCommandsBody::try_from(v).map_err(|e| e.to_string()))
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/dex/commands",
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
                .post(url)
                .header(
                    ::reqwest::header::ACCEPT,
                    ::reqwest::header::HeaderValue::from_static("application/json"),
                )
                .json(&body)
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "post_commands",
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

mod quota;

pub use quota::*;
