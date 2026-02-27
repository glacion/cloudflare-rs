use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::user_s_organizations_list_organizations`]
    ///
    ///[`Client::user_s_organizations_list_organizations`]: crate::Client::user_s_organizations_list_organizations
    #[derive(Debug, Clone)]
    pub struct UserSOrganizationsListOrganizations<'a> {
        client: &'a crate::Client,
        direction: Result<types::UserSOrganizationsListOrganizationsDirection, String>,
        match_: Result<types::UserSOrganizationsListOrganizationsMatch, String>,
        name: Result<types::IamSchemasName, String>,
        order: Result<types::UserSOrganizationsListOrganizationsOrder, String>,
        page: Result<f64, String>,
        per_page: Result<f64, String>,
        status: Result<types::UserSOrganizationsListOrganizationsStatus, String>,
    }
    impl<'a> UserSOrganizationsListOrganizations<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                direction: Err("direction was not initialized".to_string()),
                match_: Err("match_ was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                order: Err("order was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                status: Err("status was not initialized".to_string()),
            }
        }

        pub fn direction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::UserSOrganizationsListOrganizationsDirection>,
        {
            self . direction = value . try_into () . map_err (| _ | "conversion to `UserSOrganizationsListOrganizationsDirection` for direction failed" . to_string ()) ;
            self
        }

        pub fn match_<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::UserSOrganizationsListOrganizationsMatch>,
        {
            self.match_ = value.try_into().map_err(|_| {
                "conversion to `UserSOrganizationsListOrganizationsMatch` for match_ failed"
                    .to_string()
            });
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::IamSchemasName>,
        {
            self.name = value
                .try_into()
                .map_err(|_| "conversion to `IamSchemasName` for name failed".to_string());
            self
        }

        pub fn order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::UserSOrganizationsListOrganizationsOrder>,
        {
            self.order = value.try_into().map_err(|_| {
                "conversion to `UserSOrganizationsListOrganizationsOrder` for order failed"
                    .to_string()
            });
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
            V: std::convert::TryInto<types::UserSOrganizationsListOrganizationsStatus>,
        {
            self.status = value.try_into().map_err(|_| {
                "conversion to `UserSOrganizationsListOrganizationsStatus` for status failed"
                    .to_string()
            });
            self
        }

        ///Sends a `GET` request to `/user/organizations`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                direction,
                match_,
                name,
                order,
                page,
                per_page,
                status,
            } = self;
            let direction = direction.map_err(Error::InvalidRequest)?;
            let match_ = match_.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let order = order.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let status = status.map_err(Error::InvalidRequest)?;
            let url = format!("{}/user/organizations", client.baseurl,);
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
                .query(&progenitor_client::QueryParam::new("direction", &direction))
                .query(&progenitor_client::QueryParam::new("match", &match_))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new("order", &order))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("status", &status))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "user_s_organizations_list_organizations",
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
