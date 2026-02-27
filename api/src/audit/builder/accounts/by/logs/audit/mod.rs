use super::types;
use crate::{
    ByteStream, ClientHooks, ClientInfo, Error, OperationInfo, RequestBuilderExt,
    ResponseValue, encode_path,
};

    ///Builder for [`Client::audit_logs_v2_get_account_audit_logs`]
    ///
    ///[`Client::audit_logs_v2_get_account_audit_logs`]: crate::Client::audit_logs_v2_get_account_audit_logs
    #[derive(Debug, Clone)]
    pub struct AuditLogsV2GetAccountAuditLogs<'a> {
        client: &'a crate::Client,
        account_id: Result<::std::string::String, String>,
        account_name: Result<::std::vec::Vec<::std::string::String>, String>,
        account_name_not: Result<::std::vec::Vec<::std::string::String>, String>,
        action_result:
            Result<::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActionResultItem>, String>,
        action_result_not: Result<
            ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActionResultNotItem>,
            String,
        >,
        action_type:
            Result<::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActionTypeItem>, String>,
        action_type_not:
            Result<::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActionTypeNotItem>, String>,
        actor_context:
            Result<::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActorContextItem>, String>,
        actor_context_not: Result<
            ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActorContextNotItem>,
            String,
        >,
        actor_email: Result<::std::vec::Vec<::std::string::String>, String>,
        actor_email_not: Result<::std::vec::Vec<::std::string::String>, String>,
        actor_id: Result<::std::vec::Vec<::std::string::String>, String>,
        actor_id_not: Result<::std::vec::Vec<::std::string::String>, String>,
        actor_ip_address: Result<::std::vec::Vec<::std::string::String>, String>,
        actor_ip_address_not: Result<::std::vec::Vec<::std::string::String>, String>,
        actor_token_id: Result<::std::vec::Vec<::std::string::String>, String>,
        actor_token_id_not: Result<::std::vec::Vec<::std::string::String>, String>,
        actor_token_name: Result<::std::vec::Vec<::std::string::String>, String>,
        actor_token_name_not: Result<::std::vec::Vec<::std::string::String>, String>,
        actor_type:
            Result<::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActorTypeItem>, String>,
        actor_type_not:
            Result<::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActorTypeNotItem>, String>,
        audit_log_id: Result<::std::vec::Vec<::std::string::String>, String>,
        audit_log_id_not: Result<::std::vec::Vec<::std::string::String>, String>,
        before: Result<::chrono::naive::NaiveDate, String>,
        cursor: Result<::std::string::String, String>,
        direction: Result<types::AuditLogsV2GetAccountAuditLogsDirection, String>,
        id: Result<::std::vec::Vec<::std::string::String>, String>,
        id_not: Result<::std::vec::Vec<::std::string::String>, String>,
        limit: Result<f64, String>,
        raw_cf_ray_id: Result<::std::vec::Vec<::std::string::String>, String>,
        raw_cf_ray_id_not: Result<::std::vec::Vec<::std::string::String>, String>,
        raw_method: Result<::std::vec::Vec<::std::string::String>, String>,
        raw_method_not: Result<::std::vec::Vec<::std::string::String>, String>,
        raw_status_code: Result<::std::vec::Vec<i64>, String>,
        raw_status_code_not: Result<::std::vec::Vec<i64>, String>,
        raw_uri: Result<::std::vec::Vec<::std::string::String>, String>,
        raw_uri_not: Result<::std::vec::Vec<::std::string::String>, String>,
        resource_id: Result<::std::vec::Vec<::std::string::String>, String>,
        resource_id_not: Result<::std::vec::Vec<::std::string::String>, String>,
        resource_product: Result<::std::vec::Vec<::std::string::String>, String>,
        resource_product_not: Result<::std::vec::Vec<::std::string::String>, String>,
        resource_scope:
            Result<::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsResourceScopeItem>, String>,
        resource_scope_not: Result<
            ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsResourceScopeNotItem>,
            String,
        >,
        resource_type: Result<::std::vec::Vec<::std::string::String>, String>,
        resource_type_not: Result<::std::vec::Vec<::std::string::String>, String>,
        since: Result<::chrono::naive::NaiveDate, String>,
        zone_id: Result<::std::vec::Vec<::std::string::String>, String>,
        zone_id_not: Result<::std::vec::Vec<::std::string::String>, String>,
        zone_name: Result<::std::vec::Vec<::std::string::String>, String>,
        zone_name_not: Result<::std::vec::Vec<::std::string::String>, String>,
    }
    impl<'a> AuditLogsV2GetAccountAuditLogs<'a> {
        pub fn new(client: &'a crate::Client) -> Self {
            Self {
                client: client,
                account_id: Err("account_id was not initialized".to_string()),
                account_name: Err("account_name was not initialized".to_string()),
                account_name_not: Err("account_name_not was not initialized".to_string()),
                action_result: Err("action_result was not initialized".to_string()),
                action_result_not: Err("action_result_not was not initialized".to_string()),
                action_type: Err("action_type was not initialized".to_string()),
                action_type_not: Err("action_type_not was not initialized".to_string()),
                actor_context: Err("actor_context was not initialized".to_string()),
                actor_context_not: Err("actor_context_not was not initialized".to_string()),
                actor_email: Err("actor_email was not initialized".to_string()),
                actor_email_not: Err("actor_email_not was not initialized".to_string()),
                actor_id: Err("actor_id was not initialized".to_string()),
                actor_id_not: Err("actor_id_not was not initialized".to_string()),
                actor_ip_address: Err("actor_ip_address was not initialized".to_string()),
                actor_ip_address_not: Err("actor_ip_address_not was not initialized".to_string()),
                actor_token_id: Err("actor_token_id was not initialized".to_string()),
                actor_token_id_not: Err("actor_token_id_not was not initialized".to_string()),
                actor_token_name: Err("actor_token_name was not initialized".to_string()),
                actor_token_name_not: Err("actor_token_name_not was not initialized".to_string()),
                actor_type: Err("actor_type was not initialized".to_string()),
                actor_type_not: Err("actor_type_not was not initialized".to_string()),
                audit_log_id: Err("audit_log_id was not initialized".to_string()),
                audit_log_id_not: Err("audit_log_id_not was not initialized".to_string()),
                before: Err("before was not initialized".to_string()),
                cursor: Err("cursor was not initialized".to_string()),
                direction: Err("direction was not initialized".to_string()),
                id: Err("id was not initialized".to_string()),
                id_not: Err("id_not was not initialized".to_string()),
                limit: Err("limit was not initialized".to_string()),
                raw_cf_ray_id: Err("raw_cf_ray_id was not initialized".to_string()),
                raw_cf_ray_id_not: Err("raw_cf_ray_id_not was not initialized".to_string()),
                raw_method: Err("raw_method was not initialized".to_string()),
                raw_method_not: Err("raw_method_not was not initialized".to_string()),
                raw_status_code: Err("raw_status_code was not initialized".to_string()),
                raw_status_code_not: Err("raw_status_code_not was not initialized".to_string()),
                raw_uri: Err("raw_uri was not initialized".to_string()),
                raw_uri_not: Err("raw_uri_not was not initialized".to_string()),
                resource_id: Err("resource_id was not initialized".to_string()),
                resource_id_not: Err("resource_id_not was not initialized".to_string()),
                resource_product: Err("resource_product was not initialized".to_string()),
                resource_product_not: Err("resource_product_not was not initialized".to_string()),
                resource_scope: Err("resource_scope was not initialized".to_string()),
                resource_scope_not: Err("resource_scope_not was not initialized".to_string()),
                resource_type: Err("resource_type was not initialized".to_string()),
                resource_type_not: Err("resource_type_not was not initialized".to_string()),
                since: Err("since was not initialized".to_string()),
                zone_id: Err("zone_id was not initialized".to_string()),
                zone_id_not: Err("zone_id_not was not initialized".to_string()),
                zone_name: Err("zone_name was not initialized".to_string()),
                zone_name_not: Err("zone_name_not was not initialized".to_string()),
            }
        }

        pub fn account_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.account_id = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for account_id failed".to_string()
            });
            self
        }

        pub fn account_name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . account_name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for account_name failed" . to_string ()) ;
            self
        }

        pub fn account_name_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . account_name_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for account_name_not failed" . to_string ()) ;
            self
        }

        pub fn action_result<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActionResultItem>,
            >,
        {
            self . action_result = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < AuditLogsV2GetAccountAuditLogsActionResultItem >` for action_result failed" . to_string ()) ;
            self
        }

        pub fn action_result_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActionResultNotItem>,
            >,
        {
            self . action_result_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < AuditLogsV2GetAccountAuditLogsActionResultNotItem >` for action_result_not failed" . to_string ()) ;
            self
        }

        pub fn action_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActionTypeItem>,
            >,
        {
            self . action_type = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < AuditLogsV2GetAccountAuditLogsActionTypeItem >` for action_type failed" . to_string ()) ;
            self
        }

        pub fn action_type_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActionTypeNotItem>,
            >,
        {
            self . action_type_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < AuditLogsV2GetAccountAuditLogsActionTypeNotItem >` for action_type_not failed" . to_string ()) ;
            self
        }

        pub fn actor_context<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActorContextItem>,
            >,
        {
            self . actor_context = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < AuditLogsV2GetAccountAuditLogsActorContextItem >` for actor_context failed" . to_string ()) ;
            self
        }

        pub fn actor_context_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActorContextNotItem>,
            >,
        {
            self . actor_context_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < AuditLogsV2GetAccountAuditLogsActorContextNotItem >` for actor_context_not failed" . to_string ()) ;
            self
        }

        pub fn actor_email<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . actor_email = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for actor_email failed" . to_string ()) ;
            self
        }

        pub fn actor_email_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . actor_email_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for actor_email_not failed" . to_string ()) ;
            self
        }

        pub fn actor_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . actor_id = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for actor_id failed" . to_string ()) ;
            self
        }

        pub fn actor_id_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . actor_id_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for actor_id_not failed" . to_string ()) ;
            self
        }

        pub fn actor_ip_address<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . actor_ip_address = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for actor_ip_address failed" . to_string ()) ;
            self
        }

        pub fn actor_ip_address_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . actor_ip_address_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for actor_ip_address_not failed" . to_string ()) ;
            self
        }

        pub fn actor_token_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . actor_token_id = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for actor_token_id failed" . to_string ()) ;
            self
        }

        pub fn actor_token_id_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . actor_token_id_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for actor_token_id_not failed" . to_string ()) ;
            self
        }

        pub fn actor_token_name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . actor_token_name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for actor_token_name failed" . to_string ()) ;
            self
        }

        pub fn actor_token_name_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . actor_token_name_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for actor_token_name_not failed" . to_string ()) ;
            self
        }

        pub fn actor_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActorTypeItem>,
            >,
        {
            self . actor_type = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < AuditLogsV2GetAccountAuditLogsActorTypeItem >` for actor_type failed" . to_string ()) ;
            self
        }

        pub fn actor_type_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsActorTypeNotItem>,
            >,
        {
            self . actor_type_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < AuditLogsV2GetAccountAuditLogsActorTypeNotItem >` for actor_type_not failed" . to_string ()) ;
            self
        }

        pub fn audit_log_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . audit_log_id = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for audit_log_id failed" . to_string ()) ;
            self
        }

        pub fn audit_log_id_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . audit_log_id_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for audit_log_id_not failed" . to_string ()) ;
            self
        }

        pub fn before<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::naive::NaiveDate>,
        {
            self.before = value.try_into().map_err(|_| {
                "conversion to `:: chrono :: naive :: NaiveDate` for before failed".to_string()
            });
            self
        }

        pub fn cursor<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::string::String>,
        {
            self.cursor = value.try_into().map_err(|_| {
                "conversion to `:: std :: string :: String` for cursor failed".to_string()
            });
            self
        }

        pub fn direction<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<types::AuditLogsV2GetAccountAuditLogsDirection>,
        {
            self.direction = value.try_into().map_err(|_| {
                "conversion to `AuditLogsV2GetAccountAuditLogsDirection` for direction failed"
                    .to_string()
            });
            self
        }

        pub fn id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . id = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for id failed" . to_string ()) ;
            self
        }

        pub fn id_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . id_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for id_not failed" . to_string ()) ;
            self
        }

        pub fn limit<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<f64>,
        {
            self.limit = value
                .try_into()
                .map_err(|_| "conversion to `f64` for limit failed".to_string());
            self
        }

        pub fn raw_cf_ray_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . raw_cf_ray_id = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for raw_cf_ray_id failed" . to_string ()) ;
            self
        }

        pub fn raw_cf_ray_id_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . raw_cf_ray_id_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for raw_cf_ray_id_not failed" . to_string ()) ;
            self
        }

        pub fn raw_method<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . raw_method = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for raw_method failed" . to_string ()) ;
            self
        }

        pub fn raw_method_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . raw_method_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for raw_method_not failed" . to_string ()) ;
            self
        }

        pub fn raw_status_code<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<i64>>,
        {
            self.raw_status_code = value.try_into().map_err(|_| {
                "conversion to `:: std :: vec :: Vec < i64 >` for raw_status_code failed"
                    .to_string()
            });
            self
        }

        pub fn raw_status_code_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<i64>>,
        {
            self.raw_status_code_not = value.try_into().map_err(|_| {
                "conversion to `:: std :: vec :: Vec < i64 >` for raw_status_code_not failed"
                    .to_string()
            });
            self
        }

        pub fn raw_uri<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . raw_uri = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for raw_uri failed" . to_string ()) ;
            self
        }

        pub fn raw_uri_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . raw_uri_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for raw_uri_not failed" . to_string ()) ;
            self
        }

        pub fn resource_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . resource_id = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for resource_id failed" . to_string ()) ;
            self
        }

        pub fn resource_id_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . resource_id_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for resource_id_not failed" . to_string ()) ;
            self
        }

        pub fn resource_product<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . resource_product = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for resource_product failed" . to_string ()) ;
            self
        }

        pub fn resource_product_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . resource_product_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for resource_product_not failed" . to_string ()) ;
            self
        }

        pub fn resource_scope<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsResourceScopeItem>,
            >,
        {
            self . resource_scope = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < AuditLogsV2GetAccountAuditLogsResourceScopeItem >` for resource_scope failed" . to_string ()) ;
            self
        }

        pub fn resource_scope_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<
                ::std::vec::Vec<types::AuditLogsV2GetAccountAuditLogsResourceScopeNotItem>,
            >,
        {
            self . resource_scope_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < AuditLogsV2GetAccountAuditLogsResourceScopeNotItem >` for resource_scope_not failed" . to_string ()) ;
            self
        }

        pub fn resource_type<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . resource_type = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for resource_type failed" . to_string ()) ;
            self
        }

        pub fn resource_type_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . resource_type_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for resource_type_not failed" . to_string ()) ;
            self
        }

        pub fn since<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::chrono::naive::NaiveDate>,
        {
            self.since = value.try_into().map_err(|_| {
                "conversion to `:: chrono :: naive :: NaiveDate` for since failed".to_string()
            });
            self
        }

        pub fn zone_id<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . zone_id = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for zone_id failed" . to_string ()) ;
            self
        }

        pub fn zone_id_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . zone_id_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for zone_id_not failed" . to_string ()) ;
            self
        }

        pub fn zone_name<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . zone_name = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for zone_name failed" . to_string ()) ;
            self
        }

        pub fn zone_name_not<V>(mut self, value: V) -> Self
        where
            V: std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
        {
            self . zone_name_not = value . try_into () . map_err (| _ | "conversion to `:: std :: vec :: Vec < :: std :: string :: String >` for zone_name_not failed" . to_string ()) ;
            self
        }

        ///Sends a `GET` request to `/accounts/{account_id}/logs/audit`
        pub async fn send(
            self,
        ) -> Result<
            ResponseValue<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
            Error<()>,
        > {
            let Self {
                client,
                account_id,
                account_name,
                account_name_not,
                action_result,
                action_result_not,
                action_type,
                action_type_not,
                actor_context,
                actor_context_not,
                actor_email,
                actor_email_not,
                actor_id,
                actor_id_not,
                actor_ip_address,
                actor_ip_address_not,
                actor_token_id,
                actor_token_id_not,
                actor_token_name,
                actor_token_name_not,
                actor_type,
                actor_type_not,
                audit_log_id,
                audit_log_id_not,
                before,
                cursor,
                direction,
                id,
                id_not,
                limit,
                raw_cf_ray_id,
                raw_cf_ray_id_not,
                raw_method,
                raw_method_not,
                raw_status_code,
                raw_status_code_not,
                raw_uri,
                raw_uri_not,
                resource_id,
                resource_id_not,
                resource_product,
                resource_product_not,
                resource_scope,
                resource_scope_not,
                resource_type,
                resource_type_not,
                since,
                zone_id,
                zone_id_not,
                zone_name,
                zone_name_not,
            } = self;
            let account_id = account_id.map_err(Error::InvalidRequest)?;
            let account_name = account_name.map_err(Error::InvalidRequest)?;
            let account_name_not = account_name_not.map_err(Error::InvalidRequest)?;
            let action_result = action_result.map_err(Error::InvalidRequest)?;
            let action_result_not = action_result_not.map_err(Error::InvalidRequest)?;
            let action_type = action_type.map_err(Error::InvalidRequest)?;
            let action_type_not = action_type_not.map_err(Error::InvalidRequest)?;
            let actor_context = actor_context.map_err(Error::InvalidRequest)?;
            let actor_context_not = actor_context_not.map_err(Error::InvalidRequest)?;
            let actor_email = actor_email.map_err(Error::InvalidRequest)?;
            let actor_email_not = actor_email_not.map_err(Error::InvalidRequest)?;
            let actor_id = actor_id.map_err(Error::InvalidRequest)?;
            let actor_id_not = actor_id_not.map_err(Error::InvalidRequest)?;
            let actor_ip_address = actor_ip_address.map_err(Error::InvalidRequest)?;
            let actor_ip_address_not = actor_ip_address_not.map_err(Error::InvalidRequest)?;
            let actor_token_id = actor_token_id.map_err(Error::InvalidRequest)?;
            let actor_token_id_not = actor_token_id_not.map_err(Error::InvalidRequest)?;
            let actor_token_name = actor_token_name.map_err(Error::InvalidRequest)?;
            let actor_token_name_not = actor_token_name_not.map_err(Error::InvalidRequest)?;
            let actor_type = actor_type.map_err(Error::InvalidRequest)?;
            let actor_type_not = actor_type_not.map_err(Error::InvalidRequest)?;
            let audit_log_id = audit_log_id.map_err(Error::InvalidRequest)?;
            let audit_log_id_not = audit_log_id_not.map_err(Error::InvalidRequest)?;
            let before = before.map_err(Error::InvalidRequest)?;
            let cursor = cursor.map_err(Error::InvalidRequest)?;
            let direction = direction.map_err(Error::InvalidRequest)?;
            let id = id.map_err(Error::InvalidRequest)?;
            let id_not = id_not.map_err(Error::InvalidRequest)?;
            let limit = limit.map_err(Error::InvalidRequest)?;
            let raw_cf_ray_id = raw_cf_ray_id.map_err(Error::InvalidRequest)?;
            let raw_cf_ray_id_not = raw_cf_ray_id_not.map_err(Error::InvalidRequest)?;
            let raw_method = raw_method.map_err(Error::InvalidRequest)?;
            let raw_method_not = raw_method_not.map_err(Error::InvalidRequest)?;
            let raw_status_code = raw_status_code.map_err(Error::InvalidRequest)?;
            let raw_status_code_not = raw_status_code_not.map_err(Error::InvalidRequest)?;
            let raw_uri = raw_uri.map_err(Error::InvalidRequest)?;
            let raw_uri_not = raw_uri_not.map_err(Error::InvalidRequest)?;
            let resource_id = resource_id.map_err(Error::InvalidRequest)?;
            let resource_id_not = resource_id_not.map_err(Error::InvalidRequest)?;
            let resource_product = resource_product.map_err(Error::InvalidRequest)?;
            let resource_product_not = resource_product_not.map_err(Error::InvalidRequest)?;
            let resource_scope = resource_scope.map_err(Error::InvalidRequest)?;
            let resource_scope_not = resource_scope_not.map_err(Error::InvalidRequest)?;
            let resource_type = resource_type.map_err(Error::InvalidRequest)?;
            let resource_type_not = resource_type_not.map_err(Error::InvalidRequest)?;
            let since = since.map_err(Error::InvalidRequest)?;
            let zone_id = zone_id.map_err(Error::InvalidRequest)?;
            let zone_id_not = zone_id_not.map_err(Error::InvalidRequest)?;
            let zone_name = zone_name.map_err(Error::InvalidRequest)?;
            let zone_name_not = zone_name_not.map_err(Error::InvalidRequest)?;
            let url = format!(
                "{}/accounts/{}/logs/audit",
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
                    "account_name",
                    &account_name,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "account_name.not",
                    &account_name_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "action_result",
                    &action_result,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "action_result.not",
                    &action_result_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "action_type",
                    &action_type,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "action_type.not",
                    &action_type_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_context",
                    &actor_context,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_context.not",
                    &actor_context_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_email",
                    &actor_email,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_email.not",
                    &actor_email_not,
                ))
                .query(&progenitor_client::QueryParam::new("actor_id", &actor_id))
                .query(&progenitor_client::QueryParam::new(
                    "actor_id.not",
                    &actor_id_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_ip_address",
                    &actor_ip_address,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_ip_address.not",
                    &actor_ip_address_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_token_id",
                    &actor_token_id,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_token_id.not",
                    &actor_token_id_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_token_name",
                    &actor_token_name,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_token_name.not",
                    &actor_token_name_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_type",
                    &actor_type,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "actor_type.not",
                    &actor_type_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "audit_log_id",
                    &audit_log_id,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "audit_log_id.not",
                    &audit_log_id_not,
                ))
                .query(&progenitor_client::QueryParam::new("before", &before))
                .query(&progenitor_client::QueryParam::new("cursor", &cursor))
                .query(&progenitor_client::QueryParam::new("direction", &direction))
                .query(&progenitor_client::QueryParam::new("id", &id))
                .query(&progenitor_client::QueryParam::new("id.not", &id_not))
                .query(&progenitor_client::QueryParam::new("limit", &limit))
                .query(&progenitor_client::QueryParam::new(
                    "raw_cf_ray_id",
                    &raw_cf_ray_id,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "raw_cf_ray_id.not",
                    &raw_cf_ray_id_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "raw_method",
                    &raw_method,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "raw_method.not",
                    &raw_method_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "raw_status_code",
                    &raw_status_code,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "raw_status_code.not",
                    &raw_status_code_not,
                ))
                .query(&progenitor_client::QueryParam::new("raw_uri", &raw_uri))
                .query(&progenitor_client::QueryParam::new(
                    "raw_uri.not",
                    &raw_uri_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "resource_id",
                    &resource_id,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "resource_id.not",
                    &resource_id_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "resource_product",
                    &resource_product,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "resource_product.not",
                    &resource_product_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "resource_scope",
                    &resource_scope,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "resource_scope.not",
                    &resource_scope_not,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "resource_type",
                    &resource_type,
                ))
                .query(&progenitor_client::QueryParam::new(
                    "resource_type.not",
                    &resource_type_not,
                ))
                .query(&progenitor_client::QueryParam::new("since", &since))
                .query(&progenitor_client::QueryParam::new("zone_id", &zone_id))
                .query(&progenitor_client::QueryParam::new(
                    "zone_id.not",
                    &zone_id_not,
                ))
                .query(&progenitor_client::QueryParam::new("zone_name", &zone_name))
                .query(&progenitor_client::QueryParam::new(
                    "zone_name.not",
                    &zone_name_not,
                ))
                .headers(header_map)
                .build()?;
            let info = OperationInfo {
                operation_id: "audit_logs_v2_get_account_audit_logs",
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
