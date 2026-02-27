use crate::pay::types::*;

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlApiErrorResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlRestError>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::option::Option<::serde_json::Value>,
                ::std::string::String,
            >,
            success: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for PayPerCrawlApiErrorResponse {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    result: Ok(Default::default()),
                    success: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlApiErrorResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlRestError>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::serde_json::Value>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlApiErrorResponse> for super::PayPerCrawlApiErrorResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlApiErrorResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlApiErrorResponse> for PayPerCrawlApiErrorResponse {
            fn from(value: super::PayPerCrawlApiErrorResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlApiNoResultResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for PayPerCrawlApiNoResultResponse {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlApiNoResultResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PayPerCrawlResultInfo>>,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlApiNoResultResponse>
            for super::PayPerCrawlApiNoResultResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlApiNoResultResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlApiNoResultResponse>
            for PayPerCrawlApiNoResultResponse
        {
            fn from(value: super::PayPerCrawlApiNoResultResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum PayPerCrawlBotAccessMode {
        #[serde(rename = "charge")]
        Charge,
        #[serde(rename = "bypass")]
        Bypass,
    }

    impl ::std::fmt::Display for PayPerCrawlBotAccessMode {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Charge => f.write_str("charge"),
                Self::Bypass => f.write_str("bypass"),
            }
        }
    }

    impl ::std::str::FromStr for PayPerCrawlBotAccessMode {
        type Err = crate::pay::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::pay::types::error::ConversionError> {
            match value {
                "charge" => Ok(Self::Charge),
                "bypass" => Ok(Self::Bypass),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for PayPerCrawlBotAccessMode {
        type Error = crate::pay::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::pay::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for PayPerCrawlBotAccessMode {
        type Error = crate::pay::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::pay::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for PayPerCrawlBotAccessMode {
        type Error = crate::pay::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::pay::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlCreateStripeConfigResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlStripeConnectResp>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for PayPerCrawlCreateStripeConfigResponse {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlCreateStripeConfigResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PayPerCrawlStripeConnectResp>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PayPerCrawlResultInfo>>,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlCreateStripeConfigResponse>
            for super::PayPerCrawlCreateStripeConfigResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlCreateStripeConfigResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlCreateStripeConfigResponse>
            for PayPerCrawlCreateStripeConfigResponse
        {
            fn from(value: super::PayPerCrawlCreateStripeConfigResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlDaricConfig {
            bot_overrides: ::std::result::Result<
                ::std::collections::HashMap<::std::string::String, super::PayPerCrawlBotAccessMode>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            price_usd_microcents:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for PayPerCrawlDaricConfig {
            fn default() -> Self {
                Self {
                    bot_overrides: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    price_usd_microcents: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlDaricConfig {
            pub fn bot_overrides<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::PayPerCrawlBotAccessMode,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.bot_overrides = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bot_overrides: {e}"));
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
            pub fn price_usd_microcents<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.price_usd_microcents = value.try_into().map_err(|e| {
                    format!("error converting supplied value for price_usd_microcents: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlDaricConfig> for super::PayPerCrawlDaricConfig {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlDaricConfig,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    bot_overrides: value.bot_overrides?,
                    enabled: value.enabled?,
                    price_usd_microcents: value.price_usd_microcents?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlDaricConfig> for PayPerCrawlDaricConfig {
            fn from(value: super::PayPerCrawlDaricConfig) -> Self {
                Self {
                    bot_overrides: Ok(value.bot_overrides),
                    enabled: Ok(value.enabled),
                    price_usd_microcents: Ok(value.price_usd_microcents),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlDaricZoneCanBeEnabled {
            can_be_enabled:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PayPerCrawlDaricZoneCanBeEnabled {
            fn default() -> Self {
                Self {
                    can_be_enabled: Ok(Default::default()),
                    id: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlDaricZoneCanBeEnabled {
            pub fn can_be_enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.can_be_enabled = value.try_into().map_err(|e| {
                    format!("error converting supplied value for can_be_enabled: {e}")
                });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlDaricZoneCanBeEnabled>
            for super::PayPerCrawlDaricZoneCanBeEnabled
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlDaricZoneCanBeEnabled,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    can_be_enabled: value.can_be_enabled?,
                    id: value.id?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlDaricZoneCanBeEnabled>
            for PayPerCrawlDaricZoneCanBeEnabled
        {
            fn from(value: super::PayPerCrawlDaricZoneCanBeEnabled) -> Self {
                Self {
                    can_be_enabled: Ok(value.can_be_enabled),
                    id: Ok(value.id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlErrorSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PayPerCrawlErrorSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlErrorSource {
            pub fn pointer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pointer = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for pointer: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlErrorSource> for super::PayPerCrawlErrorSource {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlErrorSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlErrorSource> for PayPerCrawlErrorSource {
            fn from(value: super::PayPerCrawlErrorSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlGetConfigResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlDaricConfig>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for PayPerCrawlGetConfigResponse {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlGetConfigResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PayPerCrawlDaricConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PayPerCrawlResultInfo>>,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlGetConfigResponse> for super::PayPerCrawlGetConfigResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlGetConfigResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlGetConfigResponse> for PayPerCrawlGetConfigResponse {
            fn from(value: super::PayPerCrawlGetConfigResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlGetStripeConfigResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlStripeConnection>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for PayPerCrawlGetStripeConfigResponse {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlGetStripeConfigResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PayPerCrawlStripeConnection>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PayPerCrawlResultInfo>>,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlGetStripeConfigResponse>
            for super::PayPerCrawlGetStripeConfigResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlGetStripeConfigResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlGetStripeConfigResponse>
            for PayPerCrawlGetStripeConfigResponse
        {
            fn from(value: super::PayPerCrawlGetStripeConfigResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlMsg {
            code: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            error_chain: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            message: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            meta: ::std::result::Result<
                ::std::option::Option<::serde_json::Value>,
                ::std::string::String,
            >,
            source: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PayPerCrawlMsg {
            fn default() -> Self {
                Self {
                    code: Ok(Default::default()),
                    documentation_url: Ok(Default::default()),
                    error_chain: Ok(Default::default()),
                    message: Ok(Default::default()),
                    meta: Ok(Default::default()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlMsg {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn documentation_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.documentation_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for documentation_url: {e}")
                });
                self
            }
            pub fn error_chain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.error_chain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for error_chain: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
            pub fn meta<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::serde_json::Value>>,
                T::Error: ::std::fmt::Display,
            {
                self.meta = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for meta: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PayPerCrawlSource>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlMsg> for super::PayPerCrawlMsg {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlMsg,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    error_chain: value.error_chain?,
                    message: value.message?,
                    meta: value.meta?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlMsg> for PayPerCrawlMsg {
            fn from(value: super::PayPerCrawlMsg) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    error_chain: Ok(value.error_chain),
                    message: Ok(value.message),
                    meta: Ok(value.meta),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlQueryZonesCanBeEnabledResponse {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlMsg>,
                ::std::string::String,
            >,
            result: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlZonesCanBeEnabledPayload>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for PayPerCrawlQueryZonesCanBeEnabledResponse {
            fn default() -> Self {
                Self {
                    errors: Ok(Default::default()),
                    messages: Ok(Default::default()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlQueryZonesCanBeEnabledResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::PayPerCrawlMsg>>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::PayPerCrawlZonesCanBeEnabledPayload>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PayPerCrawlResultInfo>>,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlQueryZonesCanBeEnabledResponse>
            for super::PayPerCrawlQueryZonesCanBeEnabledResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlQueryZonesCanBeEnabledResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlQueryZonesCanBeEnabledResponse>
            for PayPerCrawlQueryZonesCanBeEnabledResponse
        {
            fn from(value: super::PayPerCrawlQueryZonesCanBeEnabledResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlRestError {
            code: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            error: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            source: ::std::result::Result<
                ::std::option::Option<super::PayPerCrawlErrorSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PayPerCrawlRestError {
            fn default() -> Self {
                Self {
                    code: Ok(Default::default()),
                    documentation_url: Ok(Default::default()),
                    error: Ok(Default::default()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlRestError {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn documentation_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.documentation_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for documentation_url: {e}")
                });
                self
            }
            pub fn error<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.error = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for error: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::PayPerCrawlErrorSource>>,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlRestError> for super::PayPerCrawlRestError {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlRestError,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    error: value.error?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlRestError> for PayPerCrawlRestError {
            fn from(value: super::PayPerCrawlRestError) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    error: Ok(value.error),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlResultInfo {
            count: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            total_pages: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for PayPerCrawlResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                    total_pages: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlResultInfo {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for page: {e}"));
                self
            }
            pub fn per_page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.per_page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for per_page: {e}"));
                self
            }
            pub fn total_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_count: {e}"));
                self
            }
            pub fn total_pages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_pages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_pages: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlResultInfo> for super::PayPerCrawlResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                    total_pages: value.total_pages?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlResultInfo> for PayPerCrawlResultInfo {
            fn from(value: super::PayPerCrawlResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                    total_pages: Ok(value.total_pages),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlSource {
            parameter: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            parameter_value_index:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            pointer: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PayPerCrawlSource {
            fn default() -> Self {
                Self {
                    parameter: Ok(Default::default()),
                    parameter_value_index: Ok(Default::default()),
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlSource {
            pub fn parameter<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.parameter = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for parameter: {e}"));
                self
            }
            pub fn parameter_value_index<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.parameter_value_index = value.try_into().map_err(|e| {
                    format!("error converting supplied value for parameter_value_index: {e}")
                });
                self
            }
            pub fn pointer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pointer = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for pointer: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlSource> for super::PayPerCrawlSource {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    parameter: value.parameter?,
                    parameter_value_index: value.parameter_value_index?,
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlSource> for PayPerCrawlSource {
            fn from(value: super::PayPerCrawlSource) -> Self {
                Self {
                    parameter: Ok(value.parameter),
                    parameter_value_index: Ok(value.parameter_value_index),
                    pointer: Ok(value.pointer),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlStripeConnectResp {
            url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PayPerCrawlStripeConnectResp {
            fn default() -> Self {
                Self {
                    url: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlStripeConnectResp {
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for url: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlStripeConnectResp> for super::PayPerCrawlStripeConnectResp {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlStripeConnectResp,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { url: value.url? })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlStripeConnectResp> for PayPerCrawlStripeConnectResp {
            fn from(value: super::PayPerCrawlStripeConnectResp) -> Self {
                Self { url: Ok(value.url) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlStripeConnection {
            connect_status: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            stripe_account_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PayPerCrawlStripeConnection {
            fn default() -> Self {
                Self {
                    connect_status: Ok(Default::default()),
                    stripe_account_id: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlStripeConnection {
            pub fn connect_status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.connect_status = value.try_into().map_err(|e| {
                    format!("error converting supplied value for connect_status: {e}")
                });
                self
            }
            pub fn stripe_account_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.stripe_account_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for stripe_account_id: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlStripeConnection> for super::PayPerCrawlStripeConnection {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlStripeConnection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connect_status: value.connect_status?,
                    stripe_account_id: value.stripe_account_id?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlStripeConnection> for PayPerCrawlStripeConnection {
            fn from(value: super::PayPerCrawlStripeConnection) -> Self {
                Self {
                    connect_status: Ok(value.connect_status),
                    stripe_account_id: Ok(value.stripe_account_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PayPerCrawlZonesCanBeEnabledPayload {
            zones: ::std::result::Result<
                ::std::vec::Vec<super::PayPerCrawlDaricZoneCanBeEnabled>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for PayPerCrawlZonesCanBeEnabledPayload {
            fn default() -> Self {
                Self {
                    zones: Ok(Default::default()),
                }
            }
        }

        impl PayPerCrawlZonesCanBeEnabledPayload {
            pub fn zones<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::PayPerCrawlDaricZoneCanBeEnabled>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.zones = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for zones: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<PayPerCrawlZonesCanBeEnabledPayload>
            for super::PayPerCrawlZonesCanBeEnabledPayload
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: PayPerCrawlZonesCanBeEnabledPayload,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    zones: value.zones?,
                })
            }
        }

        impl ::std::convert::From<super::PayPerCrawlZonesCanBeEnabledPayload>
            for PayPerCrawlZonesCanBeEnabledPayload
        {
            fn from(value: super::PayPerCrawlZonesCanBeEnabledPayload) -> Self {
                Self {
                    zones: Ok(value.zones),
                }
            }
        }
