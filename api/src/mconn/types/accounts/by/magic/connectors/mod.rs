use crate::mconn::types::*;

    ///Account identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Account identifier",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "023e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct MconnAccountId(::std::string::String);

    impl ::std::ops::Deref for MconnAccountId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<MconnAccountId> for ::std::string::String {
        fn from(value: MconnAccountId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for MconnAccountId {
        type Err = crate::mconn::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::mconn::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for MconnAccountId {
        type Error = crate::mconn::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::mconn::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for MconnAccountId {
        type Error = crate::mconn::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::mconn::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for MconnAccountId {
        type Error = crate::mconn::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::mconn::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for MconnAccountId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::mconn::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct MconnCustomerConnectorCreateRequest {
            activated: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            device: ::std::result::Result<super::MconnCustomerDeviceOptions, ::std::string::String>,
            interrupt_window_duration_hours:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            interrupt_window_hour_of_day:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            notes: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            timezone: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MconnCustomerConnectorCreateRequest {
            fn default() -> Self {
                Self {
                    activated: Ok(Default::default()),
                    device: Err("no value supplied for device".to_string()),
                    interrupt_window_duration_hours: Ok(Default::default()),
                    interrupt_window_hour_of_day: Ok(Default::default()),
                    notes: Ok(Default::default()),
                    timezone: Ok(Default::default()),
                }
            }
        }

        impl MconnCustomerConnectorCreateRequest {
            pub fn activated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.activated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activated: {e}"));
                self
            }
            pub fn device<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MconnCustomerDeviceOptions>,
                T::Error: ::std::fmt::Display,
            {
                self.device = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device: {e}"));
                self
            }
            pub fn interrupt_window_duration_hours<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_duration_hours = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for interrupt_window_duration_hours: {e}"
                    )
                });
                self
            }
            pub fn interrupt_window_hour_of_day<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.interrupt_window_hour_of_day = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interrupt_window_hour_of_day: {e}")
                });
                self
            }
            pub fn notes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.notes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for notes: {e}"));
                self
            }
            pub fn timezone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.timezone = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for timezone: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MconnCustomerConnectorCreateRequest>
            for super::MconnCustomerConnectorCreateRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MconnCustomerConnectorCreateRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    activated: value.activated?,
                    device: value.device?,
                    interrupt_window_duration_hours: value.interrupt_window_duration_hours?,
                    interrupt_window_hour_of_day: value.interrupt_window_hour_of_day?,
                    notes: value.notes?,
                    timezone: value.timezone?,
                })
            }
        }

        impl ::std::convert::From<super::MconnCustomerConnectorCreateRequest>
            for MconnCustomerConnectorCreateRequest
        {
            fn from(value: super::MconnCustomerConnectorCreateRequest) -> Self {
                Self {
                    activated: Ok(value.activated),
                    device: Ok(value.device),
                    interrupt_window_duration_hours: Ok(value.interrupt_window_duration_hours),
                    interrupt_window_hour_of_day: Ok(value.interrupt_window_hour_of_day),
                    notes: Ok(value.notes),
                    timezone: Ok(value.timezone),
                }
            }
        }
