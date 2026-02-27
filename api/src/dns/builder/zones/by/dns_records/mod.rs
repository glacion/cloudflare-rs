use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::dns_records_for_a_zone_list_dns_records`]
    ///
    ///[`Client::dns_records_for_a_zone_list_dns_records`]: crate::Client::dns_records_for_a_zone_list_dns_records
    #[derive(Debug, Clone)]
    pub struct DnsRecordsForAZoneListDnsRecords<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::DnsRecordsIdentifier, String>,
        comment: Result<::std::string::String, String>,
        comment_absent: Result<::std::string::String, String>,
        comment_contains: Result<::std::string::String, String>,
        comment_endswith: Result<::std::string::String, String>,
        comment_exact: Result<::std::string::String, String>,
        comment_present: Result<::std::string::String, String>,
        comment_startswith: Result<::std::string::String, String>,
        content: Result<::std::string::String, String>,
        content_contains: Result<::std::string::String, String>,
        content_endswith: Result<::std::string::String, String>,
        content_exact: Result<::std::string::String, String>,
        content_startswith: Result<::std::string::String, String>,
        direction: Result<types::DnsRecordsDirection, String>,
        match_: Result<types::DnsRecordsMatch, String>,
        name: Result<::std::string::String, String>,
        name_contains: Result<::std::string::String, String>,
        name_endswith: Result<::std::string::String, String>,
        name_exact: Result<::std::string::String, String>,
        name_startswith: Result<::std::string::String, String>,
        order: Result<types::DnsRecordsOrder, String>,
        page: Result<types::DnsRecordsPage, String>,
        per_page: Result<types::DnsRecordsPerPage, String>,
        proxied: Result<types::DnsRecordsProxied, String>,
        search: Result<types::DnsRecordsSearch, String>,
        tag: Result<::std::string::String, String>,
        tag_absent: Result<::std::string::String, String>,
        tag_contains: Result<::std::string::String, String>,
        tag_endswith: Result<::std::string::String, String>,
        tag_exact: Result<::std::string::String, String>,
        tag_present: Result<::std::string::String, String>,
        tag_startswith: Result<::std::string::String, String>,
        tag_match: Result<types::DnsRecordsTagMatch, String>,
        type_: Result<types::DnsRecordsType, String>,
    }
    impl<'a> DnsRecordsForAZoneListDnsRecords<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                comment: Err("comment was not initialized".to_string()),
                comment_absent: Err("comment_absent was not initialized".to_string()),
                comment_contains: Err("comment_contains was not initialized".to_string()),
                comment_endswith: Err("comment_endswith was not initialized".to_string()),
                comment_exact: Err("comment_exact was not initialized".to_string()),
                comment_present: Err("comment_present was not initialized".to_string()),
                comment_startswith: Err("comment_startswith was not initialized".to_string()),
                content: Err("content was not initialized".to_string()),
                content_contains: Err("content_contains was not initialized".to_string()),
                content_endswith: Err("content_endswith was not initialized".to_string()),
                content_exact: Err("content_exact was not initialized".to_string()),
                content_startswith: Err("content_startswith was not initialized".to_string()),
                direction: Err("direction was not initialized".to_string()),
                match_: Err("match_ was not initialized".to_string()),
                name: Err("name was not initialized".to_string()),
                name_contains: Err("name_contains was not initialized".to_string()),
                name_endswith: Err("name_endswith was not initialized".to_string()),
                name_exact: Err("name_exact was not initialized".to_string()),
                name_startswith: Err("name_startswith was not initialized".to_string()),
                order: Err("order was not initialized".to_string()),
                page: Err("page was not initialized".to_string()),
                per_page: Err("per_page was not initialized".to_string()),
                proxied: Err("proxied was not initialized".to_string()),
                search: Err("search was not initialized".to_string()),
                tag: Err("tag was not initialized".to_string()),
                tag_absent: Err("tag_absent was not initialized".to_string()),
                tag_contains: Err("tag_contains was not initialized".to_string()),
                tag_endswith: Err("tag_endswith was not initialized".to_string()),
                tag_exact: Err("tag_exact was not initialized".to_string()),
                tag_present: Err("tag_present was not initialized".to_string()),
                tag_startswith: Err("tag_startswith was not initialized".to_string()),
                tag_match: Err("tag_match was not initialized".to_string()),
                type_: Err("type_ was not initialized".to_string()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn comment<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.comment = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for comment failed".to_string()
            });
            self
        }

        pub fn comment_absent<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.comment_absent = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for comment_absent failed".to_string()
            });
            self
        }

        pub fn comment_contains<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.comment_contains = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for comment_contains failed".to_string()
            });
            self
        }

        pub fn comment_endswith<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.comment_endswith = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for comment_endswith failed".to_string()
            });
            self
        }

        pub fn comment_exact<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.comment_exact = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for comment_exact failed".to_string()
            });
            self
        }

        pub fn comment_present<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.comment_present = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for comment_present failed".to_string()
            });
            self
        }

        pub fn comment_startswith<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.comment_startswith = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for comment_startswith failed"
                    .to_string()
            });
            self
        }

        pub fn content<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.content = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for content failed".to_string()
            });
            self
        }

        pub fn content_contains<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.content_contains = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for content_contains failed".to_string()
            });
            self
        }

        pub fn content_endswith<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.content_endswith = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for content_endswith failed".to_string()
            });
            self
        }

        pub fn content_exact<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.content_exact = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for content_exact failed".to_string()
            });
            self
        }

        pub fn content_startswith<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.content_startswith = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for content_startswith failed"
                    .to_string()
            });
            self
        }

        pub fn direction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsDirection>,
        {
            self.direction = value.try_into().map_err(|_| {
                "conversion to `DnsRecordsDirection` for direction failed".to_string()
            });
            self
        }

        pub fn match_<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsMatch>,
        {
            self.match_ = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsMatch` for match_ failed".to_string());
            self
        }

        pub fn name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name failed".to_string()
            });
            self
        }

        pub fn name_contains<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name_contains = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name_contains failed".to_string()
            });
            self
        }

        pub fn name_endswith<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name_endswith = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name_endswith failed".to_string()
            });
            self
        }

        pub fn name_exact<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name_exact = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name_exact failed".to_string()
            });
            self
        }

        pub fn name_startswith<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.name_startswith = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for name_startswith failed".to_string()
            });
            self
        }

        pub fn order<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsOrder>,
        {
            self.order = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsOrder` for order failed".to_string());
            self
        }

        pub fn page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsPage>,
        {
            self.page = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsPage` for page failed".to_string());
            self
        }

        pub fn per_page<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsPerPage>,
        {
            self.per_page = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsPerPage` for per_page failed".to_string());
            self
        }

        pub fn proxied<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsProxied>,
        {
            self.proxied = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsProxied` for proxied failed".to_string());
            self
        }

        pub fn search<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsSearch>,
        {
            self.search = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsSearch` for search failed".to_string());
            self
        }

        pub fn tag<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.tag = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for tag failed".to_string()
            });
            self
        }

        pub fn tag_absent<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.tag_absent = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for tag_absent failed".to_string()
            });
            self
        }

        pub fn tag_contains<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.tag_contains = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for tag_contains failed".to_string()
            });
            self
        }

        pub fn tag_endswith<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.tag_endswith = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for tag_endswith failed".to_string()
            });
            self
        }

        pub fn tag_exact<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.tag_exact = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for tag_exact failed".to_string()
            });
            self
        }

        pub fn tag_present<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.tag_present = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for tag_present failed".to_string()
            });
            self
        }

        pub fn tag_startswith<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.tag_startswith = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for tag_startswith failed".to_string()
            });
            self
        }

        pub fn tag_match<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsTagMatch>,
        {
            self.tag_match = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsTagMatch` for tag_match failed".to_string());
            self
        }

        pub fn type_<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsType>,
        {
            self.type_ = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsType` for type_ failed".to_string());
            self
        }

        ///Sends a `GET` request to `/zones/{zone_id}/dns_records`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                comment,
                comment_absent,
                comment_contains,
                comment_endswith,
                comment_exact,
                comment_present,
                comment_startswith,
                content,
                content_contains,
                content_endswith,
                content_exact,
                content_startswith,
                direction,
                match_,
                name,
                name_contains,
                name_endswith,
                name_exact,
                name_startswith,
                order,
                page,
                per_page,
                proxied,
                search,
                tag,
                tag_absent,
                tag_contains,
                tag_endswith,
                tag_exact,
                tag_present,
                tag_startswith,
                tag_match,
                type_,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let comment = comment.map_err(Error::InvalidRequest)?;
            let comment_absent = comment_absent.map_err(Error::InvalidRequest)?;
            let comment_contains = comment_contains.map_err(Error::InvalidRequest)?;
            let comment_endswith = comment_endswith.map_err(Error::InvalidRequest)?;
            let comment_exact = comment_exact.map_err(Error::InvalidRequest)?;
            let comment_present = comment_present.map_err(Error::InvalidRequest)?;
            let comment_startswith = comment_startswith.map_err(Error::InvalidRequest)?;
            let content = content.map_err(Error::InvalidRequest)?;
            let content_contains = content_contains.map_err(Error::InvalidRequest)?;
            let content_endswith = content_endswith.map_err(Error::InvalidRequest)?;
            let content_exact = content_exact.map_err(Error::InvalidRequest)?;
            let content_startswith = content_startswith.map_err(Error::InvalidRequest)?;
            let direction = direction.map_err(Error::InvalidRequest)?;
            let match_ = match_.map_err(Error::InvalidRequest)?;
            let name = name.map_err(Error::InvalidRequest)?;
            let name_contains = name_contains.map_err(Error::InvalidRequest)?;
            let name_endswith = name_endswith.map_err(Error::InvalidRequest)?;
            let name_exact = name_exact.map_err(Error::InvalidRequest)?;
            let name_startswith = name_startswith.map_err(Error::InvalidRequest)?;
            let order = order.map_err(Error::InvalidRequest)?;
            let page = page.map_err(Error::InvalidRequest)?;
            let per_page = per_page.map_err(Error::InvalidRequest)?;
            let proxied = proxied.map_err(Error::InvalidRequest)?;
            let search = search.map_err(Error::InvalidRequest)?;
            let tag = tag.map_err(Error::InvalidRequest)?;
            let tag_absent = tag_absent.map_err(Error::InvalidRequest)?;
            let tag_contains = tag_contains.map_err(Error::InvalidRequest)?;
            let tag_endswith = tag_endswith.map_err(Error::InvalidRequest)?;
            let tag_exact = tag_exact.map_err(Error::InvalidRequest)?;
            let tag_present = tag_present.map_err(Error::InvalidRequest)?;
            let tag_startswith = tag_startswith.map_err(Error::InvalidRequest)?;
            let tag_match = tag_match.map_err(Error::InvalidRequest)?;
            let type_ = type_.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/dns_records",
                client.baseurl,
                encode_path(&zone_id.to_string()),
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
                .query(&progenitor_client::QueryParam::new("comment", &comment))
                .query(&progenitor_client::QueryParam::new(
                    "comment.absent",
                    &comment_absent,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "comment.contains",
                    &comment_contains,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "comment.endswith",
                    &comment_endswith,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "comment.exact",
                    &comment_exact,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "comment.present",
                    &comment_present,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "comment.startswith",
                    &comment_startswith,
                ))
                .query(&progenitor_client::QueryParam::new("content", &content))
                .query(&progenitor_client::QueryParam::new(
                    "content.contains",
                    &content_contains,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "content.endswith",
                    &content_endswith,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "content.exact",
                    &content_exact,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "content.startswith",
                    &content_startswith,
                ))
                .query(&progenitor_client::QueryParam::new("direction", &direction))
                .query(&progenitor_client::QueryParam::new("match", &match_))
                .query(&progenitor_client::QueryParam::new("name", &name))
                .query(&progenitor_client::QueryParam::new(
                    "name.contains",
                    &name_contains,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "name.endswith",
                    &name_endswith,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "name.exact",
                    &name_exact,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "name.startswith",
                    &name_startswith,
                ))
                .query(&progenitor_client::QueryParam::new("order", &order))
                .query(&progenitor_client::QueryParam::new("page", &page))
                .query(&progenitor_client::QueryParam::new("per_page", &per_page))
                .query(&progenitor_client::QueryParam::new("proxied", &proxied))
                .query(&progenitor_client::QueryParam::new("search", &search))
                .query(&progenitor_client::QueryParam::new("tag", &tag))
                .query(&progenitor_client::QueryParam::new(
                    "tag.absent",
                    &tag_absent,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "tag.contains",
                    &tag_contains,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "tag.endswith",
                    &tag_endswith,
                ))
                .query(&progenitor_client::QueryParam::new("tag.exact", &tag_exact))
                .query(&progenitor_client::QueryParam::new(
                    "tag.present",
                    &tag_present,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "tag.startswith",
                    &tag_startswith,
                ))
                .query(&progenitor_client::QueryParam::new("tag_match", &tag_match))
                .query(&progenitor_client::QueryParam::new("type", &type_))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "dns_records_for_a_zone_list_dns_records",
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

    ///Builder for [`Client::dns_records_for_a_zone_create_dns_record`]
    ///
    ///[`Client::dns_records_for_a_zone_create_dns_record`]: crate::Client::dns_records_for_a_zone_create_dns_record
    #[derive(Debug, Clone)]
    pub struct DnsRecordsForAZoneCreateDnsRecord<'a> {
        client: &'a crate::Client,
        zone_id: Result<types::DnsRecordsIdentifier, String>,
        body: Result<types::builder::DnsRecordsDnsRecordPost, String>,
    }
    impl<'a> DnsRecordsForAZoneCreateDnsRecord<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                zone_id: Err("zone_id was not initialized".to_string()),
                body: Ok(::std::default::Default::default()),
            }
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsIdentifier>,
        {
            self.zone_id = value
                .try_into()
                .map_err(|_| "conversion to `DnsRecordsIdentifier` for zone_id failed".to_string());
            self
        }

        pub fn body<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::DnsRecordsDnsRecordPost>,
            <V as std::convert::TryInto<types::DnsRecordsDnsRecordPost>>::Error: std::fmt::Display,
        {
            self.body = value.try_into().map(From::from).map_err(|s| {
                format!(
                    "conversion to `DnsRecordsDnsRecordPost` for body failed: {}",
                    s
                )
            });
            self
        }

        pub fn body_map<F>(mut self, f: F) -> Self
        where
            F: std::ops::FnOnce(
                types::builder::DnsRecordsDnsRecordPost,
            ) -> types::builder::DnsRecordsDnsRecordPost,
        {
            self.body = self.body.map(f);
            self
        }

        ///Sends a `POST` request to `/zones/{zone_id}/dns_records`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                zone_id,
                body,
            } = self;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let body = body
                .and_then(|v| {
                    types::DnsRecordsDnsRecordPost::try_from(v).map_err(|e| e.to_string())
                })
                .map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/zones/{}/dns_records",
                client.baseurl,
                encode_path(&zone_id.to_string()),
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
                operation_id: "dns_records_for_a_zone_create_dns_record",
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

mod batch;
mod export;
mod import;
mod scan;
mod usage;

pub use batch::*;
pub use export::*;
pub use import::*;
pub use scan::*;
pub use usage::*;
