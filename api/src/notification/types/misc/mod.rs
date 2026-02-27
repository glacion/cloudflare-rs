use crate::notification::types::*;

        #[derive(Clone, Debug)]
        pub struct NotificationPoliciesCreateANotificationPolicyBody {
            alert_interval: ::std::result::Result<
                ::std::option::Option<super::AaaAlertInterval>,
                ::std::string::String,
            >,
            alert_type: ::std::result::Result<super::AaaAlertType, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::AaaSchemasDescription>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<super::AaaEnabled, ::std::string::String>,
            filters: ::std::result::Result<
                ::std::option::Option<super::AaaFilters>,
                ::std::string::String,
            >,
            mechanisms: ::std::result::Result<super::AaaMechanisms, ::std::string::String>,
            name: ::std::result::Result<super::AaaSchemasName, ::std::string::String>,
        }

        impl ::std::default::Default for NotificationPoliciesCreateANotificationPolicyBody {
            fn default() -> Self {
                Self {
                    alert_interval: Ok(Default::default()),
                    alert_type: Err("no value supplied for alert_type".to_string()),
                    description: Ok(Default::default()),
                    enabled: Err("no value supplied for enabled".to_string()),
                    filters: Ok(Default::default()),
                    mechanisms: Err("no value supplied for mechanisms".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl NotificationPoliciesCreateANotificationPolicyBody {
            pub fn alert_interval<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaAlertInterval>>,
                T::Error: ::std::fmt::Display,
            {
                self.alert_interval = value.try_into().map_err(|e| {
                    format!("error converting supplied value for alert_interval: {e}")
                });
                self
            }
            pub fn alert_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AaaAlertType>,
                T::Error: ::std::fmt::Display,
            {
                self.alert_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for alert_type: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaSchemasDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AaaEnabled>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn filters<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaFilters>>,
                T::Error: ::std::fmt::Display,
            {
                self.filters = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for filters: {e}"));
                self
            }
            pub fn mechanisms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AaaMechanisms>,
                T::Error: ::std::fmt::Display,
            {
                self.mechanisms = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mechanisms: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AaaSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<NotificationPoliciesCreateANotificationPolicyBody>
            for super::NotificationPoliciesCreateANotificationPolicyBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NotificationPoliciesCreateANotificationPolicyBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    alert_interval: value.alert_interval?,
                    alert_type: value.alert_type?,
                    description: value.description?,
                    enabled: value.enabled?,
                    filters: value.filters?,
                    mechanisms: value.mechanisms?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::NotificationPoliciesCreateANotificationPolicyBody>
            for NotificationPoliciesCreateANotificationPolicyBody
        {
            fn from(value: super::NotificationPoliciesCreateANotificationPolicyBody) -> Self {
                Self {
                    alert_interval: Ok(value.alert_interval),
                    alert_type: Ok(value.alert_type),
                    description: Ok(value.description),
                    enabled: Ok(value.enabled),
                    filters: Ok(value.filters),
                    mechanisms: Ok(value.mechanisms),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct NotificationPoliciesUpdateANotificationPolicyBody {
            alert_interval: ::std::result::Result<
                ::std::option::Option<super::AaaAlertInterval>,
                ::std::string::String,
            >,
            alert_type: ::std::result::Result<
                ::std::option::Option<super::AaaAlertType>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::AaaSchemasDescription>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<
                ::std::option::Option<super::AaaEnabled>,
                ::std::string::String,
            >,
            filters: ::std::result::Result<
                ::std::option::Option<super::AaaFilters>,
                ::std::string::String,
            >,
            mechanisms: ::std::result::Result<
                ::std::option::Option<super::AaaMechanisms>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::AaaSchemasName>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for NotificationPoliciesUpdateANotificationPolicyBody {
            fn default() -> Self {
                Self {
                    alert_interval: Ok(Default::default()),
                    alert_type: Ok(Default::default()),
                    description: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    filters: Ok(Default::default()),
                    mechanisms: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl NotificationPoliciesUpdateANotificationPolicyBody {
            pub fn alert_interval<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaAlertInterval>>,
                T::Error: ::std::fmt::Display,
            {
                self.alert_interval = value.try_into().map_err(|e| {
                    format!("error converting supplied value for alert_interval: {e}")
                });
                self
            }
            pub fn alert_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaAlertType>>,
                T::Error: ::std::fmt::Display,
            {
                self.alert_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for alert_type: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaSchemasDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaEnabled>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn filters<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaFilters>>,
                T::Error: ::std::fmt::Display,
            {
                self.filters = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for filters: {e}"));
                self
            }
            pub fn mechanisms<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaMechanisms>>,
                T::Error: ::std::fmt::Display,
            {
                self.mechanisms = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mechanisms: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaSchemasName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<NotificationPoliciesUpdateANotificationPolicyBody>
            for super::NotificationPoliciesUpdateANotificationPolicyBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NotificationPoliciesUpdateANotificationPolicyBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    alert_interval: value.alert_interval?,
                    alert_type: value.alert_type?,
                    description: value.description?,
                    enabled: value.enabled?,
                    filters: value.filters?,
                    mechanisms: value.mechanisms?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::NotificationPoliciesUpdateANotificationPolicyBody>
            for NotificationPoliciesUpdateANotificationPolicyBody
        {
            fn from(value: super::NotificationPoliciesUpdateANotificationPolicyBody) -> Self {
                Self {
                    alert_interval: Ok(value.alert_interval),
                    alert_type: Ok(value.alert_type),
                    description: Ok(value.description),
                    enabled: Ok(value.enabled),
                    filters: Ok(value.filters),
                    mechanisms: Ok(value.mechanisms),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct NotificationWebhooksCreateAWebhookBody {
            name: ::std::result::Result<super::AaaComponentsSchemasName, ::std::string::String>,
            secret: ::std::result::Result<
                ::std::option::Option<super::AaaSecret>,
                ::std::string::String,
            >,
            url: ::std::result::Result<super::AaaUrl, ::std::string::String>,
        }

        impl ::std::default::Default for NotificationWebhooksCreateAWebhookBody {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                    secret: Ok(Default::default()),
                    url: Err("no value supplied for url".to_string()),
                }
            }
        }

        impl NotificationWebhooksCreateAWebhookBody {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AaaComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn secret<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaSecret>>,
                T::Error: ::std::fmt::Display,
            {
                self.secret = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for secret: {e}"));
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AaaUrl>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for url: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<NotificationWebhooksCreateAWebhookBody>
            for super::NotificationWebhooksCreateAWebhookBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NotificationWebhooksCreateAWebhookBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    name: value.name?,
                    secret: value.secret?,
                    url: value.url?,
                })
            }
        }

        impl ::std::convert::From<super::NotificationWebhooksCreateAWebhookBody>
            for NotificationWebhooksCreateAWebhookBody
        {
            fn from(value: super::NotificationWebhooksCreateAWebhookBody) -> Self {
                Self {
                    name: Ok(value.name),
                    secret: Ok(value.secret),
                    url: Ok(value.url),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct NotificationWebhooksUpdateAWebhookBody {
            name: ::std::result::Result<super::AaaComponentsSchemasName, ::std::string::String>,
            secret: ::std::result::Result<
                ::std::option::Option<super::AaaSecret>,
                ::std::string::String,
            >,
            url: ::std::result::Result<super::AaaUrl, ::std::string::String>,
        }

        impl ::std::default::Default for NotificationWebhooksUpdateAWebhookBody {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                    secret: Ok(Default::default()),
                    url: Err("no value supplied for url".to_string()),
                }
            }
        }

        impl NotificationWebhooksUpdateAWebhookBody {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AaaComponentsSchemasName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn secret<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::AaaSecret>>,
                T::Error: ::std::fmt::Display,
            {
                self.secret = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for secret: {e}"));
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::AaaUrl>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for url: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<NotificationWebhooksUpdateAWebhookBody>
            for super::NotificationWebhooksUpdateAWebhookBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: NotificationWebhooksUpdateAWebhookBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    name: value.name?,
                    secret: value.secret?,
                    url: value.url?,
                })
            }
        }

        impl ::std::convert::From<super::NotificationWebhooksUpdateAWebhookBody>
            for NotificationWebhooksUpdateAWebhookBody
        {
            fn from(value: super::NotificationWebhooksUpdateAWebhookBody) -> Self {
                Self {
                    name: Ok(value.name),
                    secret: Ok(value.secret),
                    url: Ok(value.url),
                }
            }
        }
