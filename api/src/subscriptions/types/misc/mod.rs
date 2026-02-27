use crate::subscriptions::types::*;

        #[derive(Clone, Debug)]
        pub struct SubscriptionsCreateBody {
            destination: ::std::result::Result<
                ::std::option::Option<super::MqEventDestination>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            events: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            source: ::std::result::Result<
                ::std::option::Option<super::MqEventSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SubscriptionsCreateBody {
            fn default() -> Self {
                Self {
                    destination: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    events: Ok(Default::default()),
                    name: Ok(Default::default()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl SubscriptionsCreateBody {
            pub fn destination<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MqEventDestination>>,
                T::Error: ::std::fmt::Display,
            {
                self.destination = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for destination: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn events<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.events = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for events: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MqEventSource>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SubscriptionsCreateBody> for super::SubscriptionsCreateBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SubscriptionsCreateBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    destination: value.destination?,
                    enabled: value.enabled?,
                    events: value.events?,
                    name: value.name?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::SubscriptionsCreateBody> for SubscriptionsCreateBody {
            fn from(value: super::SubscriptionsCreateBody) -> Self {
                Self {
                    destination: Ok(value.destination),
                    enabled: Ok(value.enabled),
                    events: Ok(value.events),
                    name: Ok(value.name),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SubscriptionsListDirection {
        #[serde(rename = "asc")]
        Asc,
        #[serde(rename = "desc")]
        Desc,
    }

    impl ::std::fmt::Display for SubscriptionsListDirection {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Asc => f.write_str("asc"),
                Self::Desc => f.write_str("desc"),
            }
        }
    }

    impl ::std::str::FromStr for SubscriptionsListDirection {
        type Err = crate::subscriptions::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::subscriptions::types::error::ConversionError> {
            match value {
                "asc" => Ok(Self::Asc),
                "desc" => Ok(Self::Desc),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SubscriptionsListDirection {
        type Error = crate::subscriptions::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::subscriptions::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SubscriptionsListDirection {
        type Error = crate::subscriptions::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::subscriptions::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SubscriptionsListDirection {
        type Error = crate::subscriptions::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::subscriptions::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SubscriptionsPatchBody {
            destination: ::std::result::Result<
                ::std::option::Option<super::MqEventDestination>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            events: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SubscriptionsPatchBody {
            fn default() -> Self {
                Self {
                    destination: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    events: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl SubscriptionsPatchBody {
            pub fn destination<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MqEventDestination>>,
                T::Error: ::std::fmt::Display,
            {
                self.destination = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for destination: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn events<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.events = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for events: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SubscriptionsPatchBody> for super::SubscriptionsPatchBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SubscriptionsPatchBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    destination: value.destination?,
                    enabled: value.enabled?,
                    events: value.events?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::SubscriptionsPatchBody> for SubscriptionsPatchBody {
            fn from(value: super::SubscriptionsPatchBody) -> Self {
                Self {
                    destination: Ok(value.destination),
                    enabled: Ok(value.enabled),
                    events: Ok(value.events),
                    name: Ok(value.name),
                }
            }
        }
