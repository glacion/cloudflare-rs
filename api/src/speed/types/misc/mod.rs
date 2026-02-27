use crate::speed::types::*;

        #[derive(Clone, Debug)]
        pub struct SpeedApiResponseCommon {
            errors: ::std::result::Result<super::SpeedMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SpeedMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpeedApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpeedApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpeedMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpeedMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpeedApiResponseCommon> for super::SpeedApiResponseCommon {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpeedApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpeedApiResponseCommon> for SpeedApiResponseCommon {
            fn from(value: super::SpeedApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpeedApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::SpeedApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::SpeedMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpeedApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpeedApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::SpeedApiResponseCommonFailureErrorsItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpeedMessages>,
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
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpeedApiResponseCommonFailure>
            for super::SpeedApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpeedApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpeedApiResponseCommonFailure> for SpeedApiResponseCommonFailure {
            fn from(value: super::SpeedApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpeedApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for SpeedApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl SpeedApiResponseCommonFailureErrorsItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpeedApiResponseCommonFailureErrorsItem>
            for super::SpeedApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpeedApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::SpeedApiResponseCommonFailureErrorsItem>
            for SpeedApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::SpeedApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpeedApiResponseSingleId {
            errors: ::std::result::Result<super::SpeedMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SpeedMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SpeedApiResponseSingleIdResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SpeedApiResponseSingleId {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SpeedApiResponseSingleId {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpeedMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpeedMessages>,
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
                    ::std::option::Option<super::SpeedApiResponseSingleIdResult>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpeedApiResponseSingleId> for super::SpeedApiResponseSingleId {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpeedApiResponseSingleId,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SpeedApiResponseSingleId> for SpeedApiResponseSingleId {
            fn from(value: super::SpeedApiResponseSingleId) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpeedApiResponseSingleIdResult {
            id: ::std::result::Result<super::SpeedIdentifier, ::std::string::String>,
        }

        impl ::std::default::Default for SpeedApiResponseSingleIdResult {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl SpeedApiResponseSingleIdResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SpeedIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpeedApiResponseSingleIdResult>
            for super::SpeedApiResponseSingleIdResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpeedApiResponseSingleIdResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::SpeedApiResponseSingleIdResult>
            for SpeedApiResponseSingleIdResult
        {
            fn from(value: super::SpeedApiResponseSingleIdResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SpeedBase {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::SpeedBaseValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpeedBase {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SpeedBase {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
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
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpeedBaseValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpeedBase> for super::SpeedBase {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpeedBase,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SpeedBase> for SpeedBase {
            fn from(value: super::SpeedBase) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SpeedBaseValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SpeedBaseValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SpeedBaseValue {
        type Err = crate::speed::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SpeedBaseValue {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SpeedBaseValue {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SpeedBaseValue {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpeedCloudflareFonts {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<super::SpeedCloudflareFontsId>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::SpeedCloudflareFontsValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpeedCloudflareFonts {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SpeedCloudflareFonts {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpeedCloudflareFontsId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SpeedCloudflareFontsValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpeedCloudflareFonts> for super::SpeedCloudflareFonts {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpeedCloudflareFonts,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SpeedCloudflareFonts> for SpeedCloudflareFonts {
            fn from(value: super::SpeedCloudflareFonts) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SpeedCloudflareFontsId {
        #[serde(rename = "fonts")]
        Fonts,
    }

    impl ::std::fmt::Display for SpeedCloudflareFontsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Fonts => f.write_str("fonts"),
            }
        }
    }

    impl ::std::str::FromStr for SpeedCloudflareFontsId {
        type Err = crate::speed::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            match value {
                "fonts" => Ok(Self::Fonts),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SpeedCloudflareFontsId {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SpeedCloudflareFontsId {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SpeedCloudflareFontsId {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpeedCloudflareSpeedBrainResponse {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::SpeedCloudflareSpeedBrainResponseValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpeedCloudflareSpeedBrainResponse {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SpeedCloudflareSpeedBrainResponse {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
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
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SpeedCloudflareSpeedBrainResponseValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpeedCloudflareSpeedBrainResponse>
            for super::SpeedCloudflareSpeedBrainResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpeedCloudflareSpeedBrainResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SpeedCloudflareSpeedBrainResponse>
            for SpeedCloudflareSpeedBrainResponse
        {
            fn from(value: super::SpeedCloudflareSpeedBrainResponse) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SpeedCloudflareSpeedBrainResponseValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SpeedCloudflareSpeedBrainResponseValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SpeedCloudflareSpeedBrainResponseValue {
        type Err = crate::speed::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SpeedCloudflareSpeedBrainResponseValue {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SpeedCloudflareSpeedBrainResponseValue {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SpeedCloudflareSpeedBrainResponseValue {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpeedCreateTestBody {
            region: ::std::result::Result<
                ::std::option::Option<super::ObservatoryRegion>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SpeedCreateTestBody {
            fn default() -> Self {
                Self {
                    region: Ok(Default::default()),
                }
            }
        }

        impl SpeedCreateTestBody {
            pub fn region<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ObservatoryRegion>>,
                T::Error: ::std::fmt::Display,
            {
                self.region = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for region: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpeedCreateTestBody> for super::SpeedCreateTestBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpeedCreateTestBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    region: value.region?,
                })
            }
        }

        impl ::std::convert::From<super::SpeedCreateTestBody> for SpeedCreateTestBody {
            fn from(value: super::SpeedCreateTestBody) -> Self {
                Self {
                    region: Ok(value.region),
                }
            }
        }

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
    pub struct SpeedIdentifier(::std::string::String);

    impl ::std::ops::Deref for SpeedIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SpeedIdentifier> for ::std::string::String {
        fn from(value: SpeedIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SpeedIdentifier {
        type Err = crate::speed::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for SpeedIdentifier {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SpeedIdentifier {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SpeedIdentifier {
        type Error = crate::speed::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::speed::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for SpeedIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::speed::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`SpeedMessages`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    []
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "uniqueItems": true,
    ///    "required": [
    ///      "code",
    ///      "message"
    ///    ],
    ///    "properties": {
    ///      "code": {
    ///        "type": "integer",
    ///        "minimum": 1000.0,
    ///        "x-auditable": true
    ///      },
    ///      "message": {
    ///        "type": "string",
    ///        "x-auditable": true
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SpeedMessages(pub ::std::vec::Vec<SpeedMessagesItem>);

    impl ::std::ops::Deref for SpeedMessages {
        type Target = ::std::vec::Vec<SpeedMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<SpeedMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<SpeedMessages> for ::std::vec::Vec<SpeedMessagesItem> {
        fn from(value: SpeedMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<SpeedMessagesItem>> for SpeedMessages {
        fn from(value: ::std::vec::Vec<SpeedMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SpeedMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for SpeedMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl SpeedMessagesItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SpeedMessagesItem> for super::SpeedMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SpeedMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::SpeedMessagesItem> for SpeedMessagesItem {
            fn from(value: super::SpeedMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }
