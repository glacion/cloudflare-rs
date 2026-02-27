use crate::waiting::types::*;

    ///Identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier.",
    ///  "examples": [
    ///    "023e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct WaitingroomIdentifier(::std::string::String);

    impl ::std::ops::Deref for WaitingroomIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomIdentifier> for ::std::string::String {
        fn from(value: WaitingroomIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for WaitingroomIdentifier {
        type Err = crate::waiting::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomIdentifier {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WaitingroomIdentifier {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WaitingroomIdentifier {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WaitingroomIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::waiting::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomQueryWaitingroom {
            additional_routes: ::std::result::Result<
                ::std::option::Option<super::WaitingroomAdditionalRoutes>,
                ::std::string::String,
            >,
            cookie_attributes: ::std::result::Result<
                ::std::option::Option<super::WaitingroomCookieAttributes>,
                ::std::string::String,
            >,
            cookie_suffix: ::std::result::Result<
                ::std::option::Option<super::WaitingroomCookieSuffix>,
                ::std::string::String,
            >,
            custom_page_html: ::std::result::Result<
                ::std::option::Option<super::WaitingroomCustomPageHtml>,
                ::std::string::String,
            >,
            default_template_language: ::std::result::Result<
                ::std::option::Option<super::WaitingroomDefaultTemplateLanguage>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::WaitingroomDescription>,
                ::std::string::String,
            >,
            disable_session_renewal: ::std::result::Result<
                ::std::option::Option<super::WaitingroomDisableSessionRenewal>,
                ::std::string::String,
            >,
            enabled_origin_commands: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEnabledOriginCommands>,
                ::std::string::String,
            >,
            host: ::std::result::Result<super::WaitingroomHost, ::std::string::String>,
            json_response_enabled: ::std::result::Result<
                ::std::option::Option<super::WaitingroomJsonResponseEnabled>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::WaitingroomName, ::std::string::String>,
            new_users_per_minute:
                ::std::result::Result<super::WaitingroomNewUsersPerMinute, ::std::string::String>,
            path: ::std::result::Result<
                ::std::option::Option<super::WaitingroomPath>,
                ::std::string::String,
            >,
            queue_all: ::std::result::Result<
                ::std::option::Option<super::WaitingroomQueueAll>,
                ::std::string::String,
            >,
            queueing_method: ::std::result::Result<
                ::std::option::Option<super::WaitingroomQueueingMethod>,
                ::std::string::String,
            >,
            queueing_status_code: ::std::result::Result<
                ::std::option::Option<super::WaitingroomQueueingStatusCode>,
                ::std::string::String,
            >,
            session_duration: ::std::result::Result<
                ::std::option::Option<super::WaitingroomSessionDuration>,
                ::std::string::String,
            >,
            suspended: ::std::result::Result<
                ::std::option::Option<super::WaitingroomSuspended>,
                ::std::string::String,
            >,
            total_active_users:
                ::std::result::Result<super::WaitingroomTotalActiveUsers, ::std::string::String>,
            turnstile_action: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTurnstileAction>,
                ::std::string::String,
            >,
            turnstile_mode: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTurnstileMode>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomQueryWaitingroom {
            fn default() -> Self {
                Self {
                    additional_routes: Ok(Default::default()),
                    cookie_attributes: Ok(Default::default()),
                    cookie_suffix: Ok(Default::default()),
                    custom_page_html: Ok(Default::default()),
                    default_template_language: Ok(Default::default()),
                    description: Ok(Default::default()),
                    disable_session_renewal: Ok(Default::default()),
                    enabled_origin_commands: Ok(Default::default()),
                    host: Err("no value supplied for host".to_string()),
                    json_response_enabled: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    new_users_per_minute: Err(
                        "no value supplied for new_users_per_minute".to_string()
                    ),
                    path: Ok(Default::default()),
                    queue_all: Ok(Default::default()),
                    queueing_method: Ok(Default::default()),
                    queueing_status_code: Ok(Default::default()),
                    session_duration: Ok(Default::default()),
                    suspended: Ok(Default::default()),
                    total_active_users: Err("no value supplied for total_active_users".to_string()),
                    turnstile_action: Ok(Default::default()),
                    turnstile_mode: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomQueryWaitingroom {
            pub fn additional_routes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomAdditionalRoutes>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.additional_routes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for additional_routes: {e}")
                });
                self
            }
            pub fn cookie_attributes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomCookieAttributes>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.cookie_attributes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cookie_attributes: {e}")
                });
                self
            }
            pub fn cookie_suffix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomCookieSuffix>>,
                T::Error: ::std::fmt::Display,
            {
                self.cookie_suffix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cookie_suffix: {e}"));
                self
            }
            pub fn custom_page_html<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomCustomPageHtml>>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_page_html = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_page_html: {e}")
                });
                self
            }
            pub fn default_template_language<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomDefaultTemplateLanguage>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.default_template_language = value.try_into().map_err(|e| {
                    format!("error converting supplied value for default_template_language: {e}")
                });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn disable_session_renewal<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomDisableSessionRenewal>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.disable_session_renewal = value.try_into().map_err(|e| {
                    format!("error converting supplied value for disable_session_renewal: {e}")
                });
                self
            }
            pub fn enabled_origin_commands<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEnabledOriginCommands>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.enabled_origin_commands = value.try_into().map_err(|e| {
                    format!("error converting supplied value for enabled_origin_commands: {e}")
                });
                self
            }
            pub fn host<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomHost>,
                T::Error: ::std::fmt::Display,
            {
                self.host = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for host: {e}"));
                self
            }
            pub fn json_response_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomJsonResponseEnabled>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.json_response_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for json_response_enabled: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn new_users_per_minute<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomNewUsersPerMinute>,
                T::Error: ::std::fmt::Display,
            {
                self.new_users_per_minute = value.try_into().map_err(|e| {
                    format!("error converting supplied value for new_users_per_minute: {e}")
                });
                self
            }
            pub fn path<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomPath>>,
                T::Error: ::std::fmt::Display,
            {
                self.path = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path: {e}"));
                self
            }
            pub fn queue_all<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomQueueAll>>,
                T::Error: ::std::fmt::Display,
            {
                self.queue_all = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for queue_all: {e}"));
                self
            }
            pub fn queueing_method<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomQueueingMethod>>,
                T::Error: ::std::fmt::Display,
            {
                self.queueing_method = value.try_into().map_err(|e| {
                    format!("error converting supplied value for queueing_method: {e}")
                });
                self
            }
            pub fn queueing_status_code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomQueueingStatusCode>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.queueing_status_code = value.try_into().map_err(|e| {
                    format!("error converting supplied value for queueing_status_code: {e}")
                });
                self
            }
            pub fn session_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomSessionDuration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.session_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for session_duration: {e}")
                });
                self
            }
            pub fn suspended<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomSuspended>>,
                T::Error: ::std::fmt::Display,
            {
                self.suspended = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for suspended: {e}"));
                self
            }
            pub fn total_active_users<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomTotalActiveUsers>,
                T::Error: ::std::fmt::Display,
            {
                self.total_active_users = value.try_into().map_err(|e| {
                    format!("error converting supplied value for total_active_users: {e}")
                });
                self
            }
            pub fn turnstile_action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomTurnstileAction>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.turnstile_action = value.try_into().map_err(|e| {
                    format!("error converting supplied value for turnstile_action: {e}")
                });
                self
            }
            pub fn turnstile_mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomTurnstileMode>>,
                T::Error: ::std::fmt::Display,
            {
                self.turnstile_mode = value.try_into().map_err(|e| {
                    format!("error converting supplied value for turnstile_mode: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomQueryWaitingroom> for super::WaitingroomQueryWaitingroom {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomQueryWaitingroom,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    additional_routes: value.additional_routes?,
                    cookie_attributes: value.cookie_attributes?,
                    cookie_suffix: value.cookie_suffix?,
                    custom_page_html: value.custom_page_html?,
                    default_template_language: value.default_template_language?,
                    description: value.description?,
                    disable_session_renewal: value.disable_session_renewal?,
                    enabled_origin_commands: value.enabled_origin_commands?,
                    host: value.host?,
                    json_response_enabled: value.json_response_enabled?,
                    name: value.name?,
                    new_users_per_minute: value.new_users_per_minute?,
                    path: value.path?,
                    queue_all: value.queue_all?,
                    queueing_method: value.queueing_method?,
                    queueing_status_code: value.queueing_status_code?,
                    session_duration: value.session_duration?,
                    suspended: value.suspended?,
                    total_active_users: value.total_active_users?,
                    turnstile_action: value.turnstile_action?,
                    turnstile_mode: value.turnstile_mode?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomQueryWaitingroom> for WaitingroomQueryWaitingroom {
            fn from(value: super::WaitingroomQueryWaitingroom) -> Self {
                Self {
                    additional_routes: Ok(value.additional_routes),
                    cookie_attributes: Ok(value.cookie_attributes),
                    cookie_suffix: Ok(value.cookie_suffix),
                    custom_page_html: Ok(value.custom_page_html),
                    default_template_language: Ok(value.default_template_language),
                    description: Ok(value.description),
                    disable_session_renewal: Ok(value.disable_session_renewal),
                    enabled_origin_commands: Ok(value.enabled_origin_commands),
                    host: Ok(value.host),
                    json_response_enabled: Ok(value.json_response_enabled),
                    name: Ok(value.name),
                    new_users_per_minute: Ok(value.new_users_per_minute),
                    path: Ok(value.path),
                    queue_all: Ok(value.queue_all),
                    queueing_method: Ok(value.queueing_method),
                    queueing_status_code: Ok(value.queueing_status_code),
                    session_duration: Ok(value.session_duration),
                    suspended: Ok(value.suspended),
                    total_active_users: Ok(value.total_active_users),
                    turnstile_action: Ok(value.turnstile_action),
                    turnstile_mode: Ok(value.turnstile_mode),
                }
            }
        }

mod settings;

pub use settings::*;
