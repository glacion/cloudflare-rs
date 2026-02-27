use crate::smart::types::*;

    #[serde(transparent)]
    pub struct SmartshieldAddress(pub ::std::string::String);

    impl ::std::ops::Deref for SmartshieldAddress {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldAddress> for ::std::string::String {
        fn from(value: SmartshieldAddress) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SmartshieldAddress {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SmartshieldAddress {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SmartshieldAddress {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldApiResponseCollection {
            errors: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            result:
                ::std::result::Result<::std::vec::Vec<::serde_json::Value>, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SmartshieldResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SmartshieldApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::serde_json::Value>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldResultInfo>>,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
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

        impl ::std::convert::TryFrom<SmartshieldApiResponseCollection>
            for super::SmartshieldApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldApiResponseCollection,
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

        impl ::std::convert::From<super::SmartshieldApiResponseCollection>
            for SmartshieldApiResponseCollection
        {
            fn from(value: super::SmartshieldApiResponseCollection) -> Self {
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
        pub struct SmartshieldApiResponseCommon {
            errors: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::SmartshieldApiResponseCommonResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SmartshieldApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldApiResponseCommonResult>,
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

        impl ::std::convert::TryFrom<SmartshieldApiResponseCommon> for super::SmartshieldApiResponseCommon {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldApiResponseCommon> for SmartshieldApiResponseCommon {
            fn from(value: super::SmartshieldApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::SmartshieldApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SmartshieldApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::SmartshieldApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<()>,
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

        impl ::std::convert::TryFrom<SmartshieldApiResponseCommonFailure>
            for super::SmartshieldApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldApiResponseCommonFailure>
            for SmartshieldApiResponseCommonFailure
        {
            fn from(value: super::SmartshieldApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl SmartshieldApiResponseCommonFailureErrorsItem {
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

        impl ::std::convert::TryFrom<SmartshieldApiResponseCommonFailureErrorsItem>
            for super::SmartshieldApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldApiResponseCommonFailureErrorsItem>
            for SmartshieldApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::SmartshieldApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///`SmartshieldApiResponseCommonResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object"
    ///    },
    ///    {
    ///      "type": "array",
    ///      "items": {}
    ///    },
    ///    {
    ///      "type": "string"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum SmartshieldApiResponseCommonResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Value>),
        String(::std::string::String),
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldApiResponseSingle {
            errors: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::SmartshieldApiResponseSingleResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldApiResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SmartshieldApiResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldApiResponseSingleResult>,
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

        impl ::std::convert::TryFrom<SmartshieldApiResponseSingle> for super::SmartshieldApiResponseSingle {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldApiResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldApiResponseSingle> for SmartshieldApiResponseSingle {
            fn from(value: super::SmartshieldApiResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`SmartshieldApiResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "object"
    ///    },
    ///    {
    ///      "type": "string"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum SmartshieldApiResponseSingleResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        String(::std::string::String),
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldBase {
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldBase {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldBase {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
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
        }

        impl ::std::convert::TryFrom<SmartshieldBase> for super::SmartshieldBase {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldBase,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    modified_on: value.modified_on?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldBase> for SmartshieldBase {
            fn from(value: super::SmartshieldBase) -> Self {
                Self {
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldCacheReserveClear {
            id: ::std::result::Result<super::SmartshieldCacheReserveClearId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldCacheReserveClear {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldCacheReserveClear {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldCacheReserveClearId>,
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
        }

        impl ::std::convert::TryFrom<SmartshieldCacheReserveClear> for super::SmartshieldCacheReserveClear {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldCacheReserveClear,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    modified_on: value.modified_on?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldCacheReserveClear> for SmartshieldCacheReserveClear {
            fn from(value: super::SmartshieldCacheReserveClear) -> Self {
                Self {
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                }
            }
        }

    ///The time that the latest Cache Reserve Clear operation completed.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The time that the latest Cache Reserve Clear operation
    /// completed.",
    ///  "examples": [
    ///    "2023-10-02T12:00:00.12345Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldCacheReserveClearEndTs(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for SmartshieldCacheReserveClearEndTs {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldCacheReserveClearEndTs>
        for ::chrono::DateTime<::chrono::offset::Utc>
    {
        fn from(value: SmartshieldCacheReserveClearEndTs) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SmartshieldCacheReserveClearEndTs {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldCacheReserveClearEndTs {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SmartshieldCacheReserveClearEndTs {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SmartshieldCacheReserveClearEndTs {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldCacheReserveClearResponseValue {
            result: ::std::result::Result<
                ::std::option::Option<super::SmartshieldCacheReserveClearResponseValueResult>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldCacheReserveClearResponseValue {
            fn default() -> Self {
                Self {
                    result: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldCacheReserveClearResponseValue {
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldCacheReserveClearResponseValueResult>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldCacheReserveClearResponseValue>
            for super::SmartshieldCacheReserveClearResponseValue
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldCacheReserveClearResponseValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    result: value.result?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldCacheReserveClearResponseValue>
            for SmartshieldCacheReserveClearResponseValue
        {
            fn from(value: super::SmartshieldCacheReserveClearResponseValue) -> Self {
                Self {
                    result: Ok(value.result),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldCacheReserveClearResponseValueResult {
            end_ts: ::std::result::Result<
                ::std::option::Option<super::SmartshieldCacheReserveClearEndTs>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                super::SmartshieldCacheReserveClearResponseValueResultId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            start_ts: ::std::result::Result<
                super::SmartshieldCacheReserveClearStartTs,
                ::std::string::String,
            >,
            state: ::std::result::Result<
                super::SmartshieldCacheReserveClearState,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldCacheReserveClearResponseValueResult {
            fn default() -> Self {
                Self {
                    end_ts: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    start_ts: Err("no value supplied for start_ts".to_string()),
                    state: Err("no value supplied for state".to_string()),
                }
            }
        }

        impl SmartshieldCacheReserveClearResponseValueResult {
            pub fn end_ts<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldCacheReserveClearEndTs>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.end_ts = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for end_ts: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SmartshieldCacheReserveClearResponseValueResultId,
                >,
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
            pub fn start_ts<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldCacheReserveClearStartTs>,
                T::Error: ::std::fmt::Display,
            {
                self.start_ts = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for start_ts: {e}"));
                self
            }
            pub fn state<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldCacheReserveClearState>,
                T::Error: ::std::fmt::Display,
            {
                self.state = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for state: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldCacheReserveClearResponseValueResult>
            for super::SmartshieldCacheReserveClearResponseValueResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldCacheReserveClearResponseValueResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    end_ts: value.end_ts?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    start_ts: value.start_ts?,
                    state: value.state?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldCacheReserveClearResponseValueResult>
            for SmartshieldCacheReserveClearResponseValueResult
        {
            fn from(value: super::SmartshieldCacheReserveClearResponseValueResult) -> Self {
                Self {
                    end_ts: Ok(value.end_ts),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    start_ts: Ok(value.start_ts),
                    state: Ok(value.state),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldCacheReserveClearResponseValueResultId {
        #[serde(rename = "cache_reserve_clear")]
        CacheReserveClear,
    }

    impl ::std::fmt::Display for SmartshieldCacheReserveClearResponseValueResultId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CacheReserveClear => f.write_str("cache_reserve_clear"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldCacheReserveClearResponseValueResultId {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "cache_reserve_clear" => Ok(Self::CacheReserveClear),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldCacheReserveClearResponseValueResultId {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The time that the latest Cache Reserve Clear operation started.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The time that the latest Cache Reserve Clear operation
    /// started.",
    ///  "examples": [
    ///    "2023-10-02T10:00:00.12345Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldCacheReserveClearStartTs(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for SmartshieldCacheReserveClearStartTs {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldCacheReserveClearStartTs>
        for ::chrono::DateTime<::chrono::offset::Utc>
    {
        fn from(value: SmartshieldCacheReserveClearStartTs) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SmartshieldCacheReserveClearStartTs {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldCacheReserveClearStartTs {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SmartshieldCacheReserveClearStartTs {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SmartshieldCacheReserveClearStartTs {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///A list of regions from which to run health checks. Null means Cloudflare
    /// will pick a default region.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A list of regions from which to run health checks. Null
    /// means Cloudflare will pick a default region.",
    ///  "examples": [
    ///    [
    ///      "WEU",
    ///      "ENAM"
    ///    ]
    ///  ],
    ///  "type": [
    ///    "array",
    ///    "null"
    ///  ],
    ///  "items": {
    ///    "description": "WNAM: Western North America, ENAM: Eastern North
    /// America, WEU: Western Europe, EEU: Eastern Europe, NSAM: Northern South
    /// America, SSAM: Southern South America, OC: Oceania, ME: Middle East,
    /// NAF: North Africa, SAF: South Africa, IN: India, SEAS: South East Asia,
    /// NEAS: North East Asia, ALL_REGIONS: all regions (BUSINESS and ENTERPRISE
    /// customers only).",
    ///    "type": "string",
    ///    "enum": [
    ///      "WNAM",
    ///      "ENAM",
    ///      "WEU",
    ///      "EEU",
    ///      "NSAM",
    ///      "SSAM",
    ///      "OC",
    ///      "ME",
    ///      "NAF",
    ///      "SAF",
    ///      "SEAS",
    ///      "NEAS",
    ///      "ALL_REGIONS"
    ///    ]
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldCheckRegions(
        pub ::std::option::Option<::std::vec::Vec<SmartshieldCheckRegionsInnerItem>>,
    );

    impl ::std::ops::Deref for SmartshieldCheckRegions {
        type Target = ::std::option::Option<::std::vec::Vec<SmartshieldCheckRegionsInnerItem>>;
        fn deref(
            &self,
        ) -> &::std::option::Option<::std::vec::Vec<SmartshieldCheckRegionsInnerItem>> {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldCheckRegions>
        for ::std::option::Option<::std::vec::Vec<SmartshieldCheckRegionsInnerItem>>
    {
        fn from(value: SmartshieldCheckRegions) -> Self {
            value.0
        }
    }

    ///The number of consecutive fails required from a health check before
    /// changing the health to unhealthy.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of consecutive fails required from a health
    /// check before changing the health to unhealthy.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldConsecutiveFails(pub i64);

    impl ::std::ops::Deref for SmartshieldConsecutiveFails {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldConsecutiveFails> for i64 {
        fn from(value: SmartshieldConsecutiveFails) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for SmartshieldConsecutiveFails {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SmartshieldConsecutiveFails {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldConsecutiveFails {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SmartshieldConsecutiveFails {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SmartshieldConsecutiveFails {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The number of consecutive successes required from a health check before
    /// changing the health to healthy.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of consecutive successes required from a
    /// health check before changing the health to healthy.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldConsecutiveSuccesses(pub i64);

    impl ::std::ops::Deref for SmartshieldConsecutiveSuccesses {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldConsecutiveSuccesses> for i64 {
        fn from(value: SmartshieldConsecutiveSuccesses) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for SmartshieldConsecutiveSuccesses {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SmartshieldConsecutiveSuccesses {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldConsecutiveSuccesses {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SmartshieldConsecutiveSuccesses {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SmartshieldConsecutiveSuccesses {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldHealthchecks {
            address: ::std::result::Result<
                ::std::option::Option<super::SmartshieldAddress>,
                ::std::string::String,
            >,
            check_regions: ::std::result::Result<
                ::std::option::Option<super::SmartshieldCheckRegions>,
                ::std::string::String,
            >,
            consecutive_fails: ::std::result::Result<
                ::std::option::Option<super::SmartshieldConsecutiveFails>,
                ::std::string::String,
            >,
            consecutive_successes: ::std::result::Result<
                ::std::option::Option<super::SmartshieldConsecutiveSuccesses>,
                ::std::string::String,
            >,
            created_on: ::std::result::Result<
                ::std::option::Option<super::SmartshieldTimestamp>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::SmartshieldDescription>,
                ::std::string::String,
            >,
            failure_reason: ::std::result::Result<
                ::std::option::Option<super::SmartshieldFailureReason>,
                ::std::string::String,
            >,
            http_config: ::std::result::Result<
                ::std::option::Option<super::SmartshieldHttpConfig>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::SmartshieldIdentifier>,
                ::std::string::String,
            >,
            interval: ::std::result::Result<
                ::std::option::Option<super::SmartshieldInterval>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<super::SmartshieldTimestamp>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::SmartshieldName>,
                ::std::string::String,
            >,
            retries: ::std::result::Result<
                ::std::option::Option<super::SmartshieldRetries>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::SmartshieldStatus>,
                ::std::string::String,
            >,
            suspended: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSuspended>,
                ::std::string::String,
            >,
            tcp_config: ::std::result::Result<
                ::std::option::Option<super::SmartshieldTcpConfig>,
                ::std::string::String,
            >,
            timeout: ::std::result::Result<
                ::std::option::Option<super::SmartshieldTimeout>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::SmartshieldType>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldHealthchecks {
            fn default() -> Self {
                Self {
                    address: Ok(Default::default()),
                    check_regions: Ok(Default::default()),
                    consecutive_fails: Ok(Default::default()),
                    consecutive_successes: Ok(Default::default()),
                    created_on: Ok(Default::default()),
                    description: Ok(Default::default()),
                    failure_reason: Ok(Default::default()),
                    http_config: Ok(Default::default()),
                    id: Ok(Default::default()),
                    interval: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    name: Ok(Default::default()),
                    retries: Ok(Default::default()),
                    status: Ok(Default::default()),
                    suspended: Ok(Default::default()),
                    tcp_config: Ok(Default::default()),
                    timeout: Ok(Default::default()),
                    type_: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldHealthchecks {
            pub fn address<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldAddress>>,
                T::Error: ::std::fmt::Display,
            {
                self.address = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for address: {e}"));
                self
            }
            pub fn check_regions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldCheckRegions>>,
                T::Error: ::std::fmt::Display,
            {
                self.check_regions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for check_regions: {e}"));
                self
            }
            pub fn consecutive_fails<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldConsecutiveFails>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.consecutive_fails = value.try_into().map_err(|e| {
                    format!("error converting supplied value for consecutive_fails: {e}")
                });
                self
            }
            pub fn consecutive_successes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldConsecutiveSuccesses>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.consecutive_successes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for consecutive_successes: {e}")
                });
                self
            }
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn failure_reason<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldFailureReason>>,
                T::Error: ::std::fmt::Display,
            {
                self.failure_reason = value.try_into().map_err(|e| {
                    format!("error converting supplied value for failure_reason: {e}")
                });
                self
            }
            pub fn http_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldHttpConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.http_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for http_config: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn interval<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldInterval>>,
                T::Error: ::std::fmt::Display,
            {
                self.interval = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for interval: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn retries<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldRetries>>,
                T::Error: ::std::fmt::Display,
            {
                self.retries = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for retries: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldStatus>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn suspended<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldSuspended>>,
                T::Error: ::std::fmt::Display,
            {
                self.suspended = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for suspended: {e}"));
                self
            }
            pub fn tcp_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldTcpConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.tcp_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tcp_config: {e}"));
                self
            }
            pub fn timeout<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldTimeout>>,
                T::Error: ::std::fmt::Display,
            {
                self.timeout = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for timeout: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldType>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldHealthchecks> for super::SmartshieldHealthchecks {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldHealthchecks,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    address: value.address?,
                    check_regions: value.check_regions?,
                    consecutive_fails: value.consecutive_fails?,
                    consecutive_successes: value.consecutive_successes?,
                    created_on: value.created_on?,
                    description: value.description?,
                    failure_reason: value.failure_reason?,
                    http_config: value.http_config?,
                    id: value.id?,
                    interval: value.interval?,
                    modified_on: value.modified_on?,
                    name: value.name?,
                    retries: value.retries?,
                    status: value.status?,
                    suspended: value.suspended?,
                    tcp_config: value.tcp_config?,
                    timeout: value.timeout?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldHealthchecks> for SmartshieldHealthchecks {
            fn from(value: super::SmartshieldHealthchecks) -> Self {
                Self {
                    address: Ok(value.address),
                    check_regions: Ok(value.check_regions),
                    consecutive_fails: Ok(value.consecutive_fails),
                    consecutive_successes: Ok(value.consecutive_successes),
                    created_on: Ok(value.created_on),
                    description: Ok(value.description),
                    failure_reason: Ok(value.failure_reason),
                    http_config: Ok(value.http_config),
                    id: Ok(value.id),
                    interval: Ok(value.interval),
                    modified_on: Ok(value.modified_on),
                    name: Ok(value.name),
                    retries: Ok(value.retries),
                    status: Ok(value.status),
                    suspended: Ok(value.suspended),
                    tcp_config: Ok(value.tcp_config),
                    timeout: Ok(value.timeout),
                    type_: Ok(value.type_),
                }
            }
        }

    ///Parameters specific to an HTTP or HTTPS health check.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Parameters specific to an HTTP or HTTPS health check.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "allow_insecure": {
    ///      "description": "Do not validate the certificate when the health
    /// check uses HTTPS.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "expected_body": {
    ///      "description": "A case-insensitive sub-string to look for in the
    /// response body. If this string is not found, the origin will be marked as
    /// unhealthy.",
    ///      "examples": [
    ///        "success"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "expected_codes": {
    ///      "description": "The expected HTTP response codes (e.g. \"200\") or
    /// code ranges (e.g. \"2xx\" for all codes starting with 2) of the health
    /// check.",
    ///      "examples": [
    ///        [
    ///          "2xx",
    ///          "302"
    ///        ]
    ///      ],
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "type": "string"
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "follow_redirects": {
    ///      "description": "Follow redirects if the origin returns a 3xx status
    /// code.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "header": {
    ///      "description": "The HTTP request headers to send in the health
    /// check. It is recommended you set a Host header by default. The
    /// User-Agent header cannot be overridden.",
    ///      "examples": [
    ///        {
    ///          "Host": [
    ///            "example.com"
    ///          ],
    ///          "X-App-ID": [
    ///            "abc123"
    ///          ]
    ///        }
    ///      ],
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "additionalProperties": {
    ///        "type": "array",
    ///        "items": {
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    },
    ///    "method": {
    ///      "description": "The HTTP method to use for the health check.",
    ///      "type": "string",
    ///      "enum": [
    ///        "GET",
    ///        "HEAD"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "path": {
    ///      "description": "The endpoint path to health check against.",
    ///      "examples": [
    ///        "/health"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "port": {
    ///      "description": "Port number to connect to for the health check.
    /// Defaults to 80 if type is HTTP or 443 if type is HTTPS.",
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldHttpConfig(pub ::std::option::Option<SmartshieldHttpConfigInner>);

    impl ::std::ops::Deref for SmartshieldHttpConfig {
        type Target = ::std::option::Option<SmartshieldHttpConfigInner>;
        fn deref(&self) -> &::std::option::Option<SmartshieldHttpConfigInner> {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldHttpConfig>
        for ::std::option::Option<SmartshieldHttpConfigInner>
    {
        fn from(value: SmartshieldHttpConfig) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<SmartshieldHttpConfigInner>>
        for SmartshieldHttpConfig
    {
        fn from(value: ::std::option::Option<SmartshieldHttpConfigInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldHttpConfigInner {
            allow_insecure:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            expected_body: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            expected_codes: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                ::std::string::String,
            >,
            follow_redirects:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            header: ::std::result::Result<
                ::std::option::Option<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        ::std::vec::Vec<::std::string::String>,
                    >,
                >,
                ::std::string::String,
            >,
            method: ::std::result::Result<
                ::std::option::Option<super::SmartshieldHttpConfigInnerMethod>,
                ::std::string::String,
            >,
            path: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            port: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldHttpConfigInner {
            fn default() -> Self {
                Self {
                    allow_insecure: Ok(Default::default()),
                    expected_body: Ok(Default::default()),
                    expected_codes: Ok(Default::default()),
                    follow_redirects: Ok(Default::default()),
                    header: Ok(Default::default()),
                    method: Ok(Default::default()),
                    path: Ok(Default::default()),
                    port: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldHttpConfigInner {
            pub fn allow_insecure<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.allow_insecure = value.try_into().map_err(|e| {
                    format!("error converting supplied value for allow_insecure: {e}")
                });
                self
            }
            pub fn expected_body<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.expected_body = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expected_body: {e}"));
                self
            }
            pub fn expected_codes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.expected_codes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for expected_codes: {e}")
                });
                self
            }
            pub fn follow_redirects<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.follow_redirects = value.try_into().map_err(|e| {
                    format!("error converting supplied value for follow_redirects: {e}")
                });
                self
            }
            pub fn header<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        ::std::collections::HashMap<
                            ::std::string::String,
                            ::std::vec::Vec<::std::string::String>,
                        >,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.header = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for header: {e}"));
                self
            }
            pub fn method<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldHttpConfigInnerMethod>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.method = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for method: {e}"));
                self
            }
            pub fn path<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.path = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for path: {e}"));
                self
            }
            pub fn port<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.port = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for port: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldHttpConfigInner> for super::SmartshieldHttpConfigInner {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldHttpConfigInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    allow_insecure: value.allow_insecure?,
                    expected_body: value.expected_body?,
                    expected_codes: value.expected_codes?,
                    follow_redirects: value.follow_redirects?,
                    header: value.header?,
                    method: value.method?,
                    path: value.path?,
                    port: value.port?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldHttpConfigInner> for SmartshieldHttpConfigInner {
            fn from(value: super::SmartshieldHttpConfigInner) -> Self {
                Self {
                    allow_insecure: Ok(value.allow_insecure),
                    expected_body: Ok(value.expected_body),
                    expected_codes: Ok(value.expected_codes),
                    follow_redirects: Ok(value.follow_redirects),
                    header: Ok(value.header),
                    method: Ok(value.method),
                    path: Ok(value.path),
                    port: Ok(value.port),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldHttpConfigInnerMethod {
        #[serde(rename = "GET")]
        Get,
        #[serde(rename = "HEAD")]
        Head,
    }

    impl ::std::fmt::Display for SmartshieldHttpConfigInnerMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Get => f.write_str("GET"),
                Self::Head => f.write_str("HEAD"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldHttpConfigInnerMethod {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "GET" => Ok(Self::Get),
                "HEAD" => Ok(Self::Head),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldHttpConfigInnerMethod {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SmartshieldHttpConfigInnerMethod {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SmartshieldHttpConfigInnerMethod {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier.",
    ///  "readOnly": true,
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
    pub struct SmartshieldIdentifier(::std::string::String);

    impl ::std::ops::Deref for SmartshieldIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldIdentifier> for ::std::string::String {
        fn from(value: SmartshieldIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SmartshieldIdentifier {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldIdentifier {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SmartshieldIdentifier {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SmartshieldIdentifier {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for SmartshieldIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::smart::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The interval between each health check. Shorter intervals may give
    /// quicker notifications if the origin status changes, but will increase
    /// load on the origin as we check from multiple locations.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The interval between each health check. Shorter
    /// intervals may give quicker notifications if the origin status changes,
    /// but will increase load on the origin as we check from multiple
    /// locations.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldInterval(pub i64);

    impl ::std::ops::Deref for SmartshieldInterval {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldInterval> for i64 {
        fn from(value: SmartshieldInterval) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for SmartshieldInterval {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SmartshieldInterval {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldInterval {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SmartshieldInterval {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SmartshieldInterval {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`SmartshieldMessages`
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
    ///        "minimum": 1000.0
    ///      },
    ///      "message": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldMessages(pub ::std::vec::Vec<SmartshieldMessagesItem>);

    impl ::std::ops::Deref for SmartshieldMessages {
        type Target = ::std::vec::Vec<SmartshieldMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<SmartshieldMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldMessages> for ::std::vec::Vec<SmartshieldMessagesItem> {
        fn from(value: SmartshieldMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<SmartshieldMessagesItem>> for SmartshieldMessages {
        fn from(value: ::std::vec::Vec<SmartshieldMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl SmartshieldMessagesItem {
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

        impl ::std::convert::TryFrom<SmartshieldMessagesItem> for super::SmartshieldMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldMessagesItem> for SmartshieldMessagesItem {
            fn from(value: super::SmartshieldMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldName(pub ::std::string::String);

    impl ::std::ops::Deref for SmartshieldName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldName> for ::std::string::String {
        fn from(value: SmartshieldName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SmartshieldName {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SmartshieldName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SmartshieldName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldQueryHealthcheck {
            address: ::std::result::Result<super::SmartshieldAddress, ::std::string::String>,
            check_regions: ::std::result::Result<
                ::std::option::Option<super::SmartshieldCheckRegions>,
                ::std::string::String,
            >,
            consecutive_fails: ::std::result::Result<
                ::std::option::Option<super::SmartshieldConsecutiveFails>,
                ::std::string::String,
            >,
            consecutive_successes: ::std::result::Result<
                ::std::option::Option<super::SmartshieldConsecutiveSuccesses>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::SmartshieldDescription>,
                ::std::string::String,
            >,
            http_config: ::std::result::Result<
                ::std::option::Option<super::SmartshieldHttpConfig>,
                ::std::string::String,
            >,
            interval: ::std::result::Result<
                ::std::option::Option<super::SmartshieldInterval>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::SmartshieldName, ::std::string::String>,
            retries: ::std::result::Result<
                ::std::option::Option<super::SmartshieldRetries>,
                ::std::string::String,
            >,
            suspended: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSuspended>,
                ::std::string::String,
            >,
            tcp_config: ::std::result::Result<
                ::std::option::Option<super::SmartshieldTcpConfig>,
                ::std::string::String,
            >,
            timeout: ::std::result::Result<
                ::std::option::Option<super::SmartshieldTimeout>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::SmartshieldType>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldQueryHealthcheck {
            fn default() -> Self {
                Self {
                    address: Err("no value supplied for address".to_string()),
                    check_regions: Ok(Default::default()),
                    consecutive_fails: Ok(Default::default()),
                    consecutive_successes: Ok(Default::default()),
                    description: Ok(Default::default()),
                    http_config: Ok(Default::default()),
                    interval: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    retries: Ok(Default::default()),
                    suspended: Ok(Default::default()),
                    tcp_config: Ok(Default::default()),
                    timeout: Ok(Default::default()),
                    type_: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldQueryHealthcheck {
            pub fn address<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldAddress>,
                T::Error: ::std::fmt::Display,
            {
                self.address = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for address: {e}"));
                self
            }
            pub fn check_regions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldCheckRegions>>,
                T::Error: ::std::fmt::Display,
            {
                self.check_regions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for check_regions: {e}"));
                self
            }
            pub fn consecutive_fails<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldConsecutiveFails>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.consecutive_fails = value.try_into().map_err(|e| {
                    format!("error converting supplied value for consecutive_fails: {e}")
                });
                self
            }
            pub fn consecutive_successes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldConsecutiveSuccesses>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.consecutive_successes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for consecutive_successes: {e}")
                });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn http_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldHttpConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.http_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for http_config: {e}"));
                self
            }
            pub fn interval<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldInterval>>,
                T::Error: ::std::fmt::Display,
            {
                self.interval = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for interval: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn retries<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldRetries>>,
                T::Error: ::std::fmt::Display,
            {
                self.retries = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for retries: {e}"));
                self
            }
            pub fn suspended<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldSuspended>>,
                T::Error: ::std::fmt::Display,
            {
                self.suspended = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for suspended: {e}"));
                self
            }
            pub fn tcp_config<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldTcpConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.tcp_config = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tcp_config: {e}"));
                self
            }
            pub fn timeout<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldTimeout>>,
                T::Error: ::std::fmt::Display,
            {
                self.timeout = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for timeout: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldType>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldQueryHealthcheck> for super::SmartshieldQueryHealthcheck {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldQueryHealthcheck,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    address: value.address?,
                    check_regions: value.check_regions?,
                    consecutive_fails: value.consecutive_fails?,
                    consecutive_successes: value.consecutive_successes?,
                    description: value.description?,
                    http_config: value.http_config?,
                    interval: value.interval?,
                    name: value.name?,
                    retries: value.retries?,
                    suspended: value.suspended?,
                    tcp_config: value.tcp_config?,
                    timeout: value.timeout?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldQueryHealthcheck> for SmartshieldQueryHealthcheck {
            fn from(value: super::SmartshieldQueryHealthcheck) -> Self {
                Self {
                    address: Ok(value.address),
                    check_regions: Ok(value.check_regions),
                    consecutive_fails: Ok(value.consecutive_fails),
                    consecutive_successes: Ok(value.consecutive_successes),
                    description: Ok(value.description),
                    http_config: Ok(value.http_config),
                    interval: Ok(value.interval),
                    name: Ok(value.name),
                    retries: Ok(value.retries),
                    suspended: Ok(value.suspended),
                    tcp_config: Ok(value.tcp_config),
                    timeout: Ok(value.timeout),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldResponseCollection {
            errors: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::SmartshieldHealthchecks>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SmartshieldResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SmartshieldResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::SmartshieldHealthchecks>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldResultInfo>>,
                T::Error: ::std::fmt::Display,
            {
                self.result_info = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result_info: {e}"));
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

        impl ::std::convert::TryFrom<SmartshieldResponseCollection>
            for super::SmartshieldResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldResponseCollection,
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

        impl ::std::convert::From<super::SmartshieldResponseCollection> for SmartshieldResponseCollection {
            fn from(value: super::SmartshieldResponseCollection) -> Self {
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
        pub struct SmartshieldResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldResultInfo {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for page: {e}"));
                self
            }
            pub fn per_page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.per_page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for per_page: {e}"));
                self
            }
            pub fn total_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_count: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldResultInfo> for super::SmartshieldResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldResultInfo> for SmartshieldResultInfo {
            fn from(value: super::SmartshieldResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

    ///The number of retries to attempt in case of a timeout before marking the
    /// origin as unhealthy. Retries are attempted immediately.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of retries to attempt in case of a timeout
    /// before marking the origin as unhealthy. Retries are attempted
    /// immediately.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldRetries(pub i64);

    impl ::std::ops::Deref for SmartshieldRetries {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldRetries> for i64 {
        fn from(value: SmartshieldRetries) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for SmartshieldRetries {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SmartshieldRetries {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldRetries {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SmartshieldRetries {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SmartshieldRetries {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSingleHcIdResponse {
            errors: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::SmartshieldSingleHcIdResponseResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldSingleHcIdResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SmartshieldSingleHcIdResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldSingleHcIdResponseResult>,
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

        impl ::std::convert::TryFrom<SmartshieldSingleHcIdResponse>
            for super::SmartshieldSingleHcIdResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSingleHcIdResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSingleHcIdResponse> for SmartshieldSingleHcIdResponse {
            fn from(value: super::SmartshieldSingleHcIdResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSingleHcIdResponseResult {
            id: ::std::result::Result<
                ::std::option::Option<super::SmartshieldIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSingleHcIdResponseResult {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSingleHcIdResponseResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SmartshieldIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSingleHcIdResponseResult>
            for super::SmartshieldSingleHcIdResponseResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSingleHcIdResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::SmartshieldSingleHcIdResponseResult>
            for SmartshieldSingleHcIdResponseResult
        {
            fn from(value: super::SmartshieldSingleHcIdResponseResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSingleHcResponse {
            errors: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            result: ::std::result::Result<super::SmartshieldHealthchecks, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldSingleHcResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SmartshieldSingleHcResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldHealthchecks>,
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

        impl ::std::convert::TryFrom<SmartshieldSingleHcResponse> for super::SmartshieldSingleHcResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSingleHcResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSingleHcResponse> for SmartshieldSingleHcResponse {
            fn from(value: super::SmartshieldSingleHcResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSingleSmartShieldGetResponse {
            errors: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::SmartshieldSingleSmartShieldGetResponseResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldSingleSmartShieldGetResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SmartshieldSingleSmartShieldGetResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldSingleSmartShieldGetResponseResult>,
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

        impl ::std::convert::TryFrom<SmartshieldSingleSmartShieldGetResponse>
            for super::SmartshieldSingleSmartShieldGetResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSingleSmartShieldGetResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSingleSmartShieldGetResponse>
            for SmartshieldSingleSmartShieldGetResponse
        {
            fn from(value: super::SmartshieldSingleSmartShieldGetResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSingleSmartShieldGetResponseResult {
            cache_reserve: ::std::result::Result<
                super::SmartshieldSingleSmartShieldGetResponseResultCacheReserve,
                ::std::string::String,
            >,
            healthchecks_count: ::std::result::Result<i64, ::std::string::String>,
            regional_tiered_cache: ::std::result::Result<
                super::SmartshieldSingleSmartShieldGetResponseResultRegionalTieredCache,
                ::std::string::String,
            >,
            smart_routing: ::std::result::Result<
                super::SmartshieldSingleSmartShieldGetResponseResultSmartRouting,
                ::std::string::String,
            >,
            smart_tiered_cache: ::std::result::Result<
                super::SmartshieldSingleSmartShieldGetResponseResultSmartTieredCache,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSingleSmartShieldGetResponseResult {
            fn default() -> Self {
                Self {
                    cache_reserve: Err("no value supplied for cache_reserve".to_string()),
                    healthchecks_count: Err("no value supplied for healthchecks_count".to_string()),
                    regional_tiered_cache: Err(
                        "no value supplied for regional_tiered_cache".to_string()
                    ),
                    smart_routing: Err("no value supplied for smart_routing".to_string()),
                    smart_tiered_cache: Err("no value supplied for smart_tiered_cache".to_string()),
                }
            }
        }

        impl SmartshieldSingleSmartShieldGetResponseResult {
            pub fn cache_reserve<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SmartshieldSingleSmartShieldGetResponseResultCacheReserve,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.cache_reserve = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cache_reserve: {e}"));
                self
            }
            pub fn healthchecks_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.healthchecks_count = value.try_into().map_err(|e| {
                    format!("error converting supplied value for healthchecks_count: {e}")
                });
                self
            }
            pub fn regional_tiered_cache<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SmartshieldSingleSmartShieldGetResponseResultRegionalTieredCache,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.regional_tiered_cache = value.try_into().map_err(|e| {
                    format!("error converting supplied value for regional_tiered_cache: {e}")
                });
                self
            }
            pub fn smart_routing<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SmartshieldSingleSmartShieldGetResponseResultSmartRouting,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.smart_routing = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for smart_routing: {e}"));
                self
            }
            pub fn smart_tiered_cache<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SmartshieldSingleSmartShieldGetResponseResultSmartTieredCache,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.smart_tiered_cache = value.try_into().map_err(|e| {
                    format!("error converting supplied value for smart_tiered_cache: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSingleSmartShieldGetResponseResult>
            for super::SmartshieldSingleSmartShieldGetResponseResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSingleSmartShieldGetResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cache_reserve: value.cache_reserve?,
                    healthchecks_count: value.healthchecks_count?,
                    regional_tiered_cache: value.regional_tiered_cache?,
                    smart_routing: value.smart_routing?,
                    smart_tiered_cache: value.smart_tiered_cache?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSingleSmartShieldGetResponseResult>
            for SmartshieldSingleSmartShieldGetResponseResult
        {
            fn from(value: super::SmartshieldSingleSmartShieldGetResponseResult) -> Self {
                Self {
                    cache_reserve: Ok(value.cache_reserve),
                    healthchecks_count: Ok(value.healthchecks_count),
                    regional_tiered_cache: Ok(value.regional_tiered_cache),
                    smart_routing: Ok(value.smart_routing),
                    smart_tiered_cache: Ok(value.smart_tiered_cache),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSingleSmartShieldGetResponseResultCacheReserve {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSingleSmartShieldGetResponseResultCacheReserveValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSingleSmartShieldGetResponseResultCacheReserve {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSingleSmartShieldGetResponseResultCacheReserve {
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
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSingleSmartShieldGetResponseResultCacheReserveValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSingleSmartShieldGetResponseResultCacheReserve>
            for super::SmartshieldSingleSmartShieldGetResponseResultCacheReserve
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSingleSmartShieldGetResponseResultCacheReserve,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSingleSmartShieldGetResponseResultCacheReserve>
            for SmartshieldSingleSmartShieldGetResponseResultCacheReserve
        {
            fn from(
                value: super::SmartshieldSingleSmartShieldGetResponseResultCacheReserve,
            ) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSingleSmartShieldGetResponseResultCacheReserveValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSingleSmartShieldGetResponseResultCacheReserveValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSingleSmartShieldGetResponseResultCacheReserveValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSingleSmartShieldGetResponseResultRegionalTieredCache {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSingleSmartShieldGetResponseResultRegionalTieredCacheValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSingleSmartShieldGetResponseResultRegionalTieredCache {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSingleSmartShieldGetResponseResultRegionalTieredCache {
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
            }            pub fn value < T > (mut self , value : T) -> Self where T : :: std :: convert :: TryInto < :: std :: option :: Option < super :: SmartshieldSingleSmartShieldGetResponseResultRegionalTieredCacheValue > > , T :: Error : :: std :: fmt :: Display ,{
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSingleSmartShieldGetResponseResultRegionalTieredCacheValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSingleSmartShieldGetResponseResultRegionalTieredCacheValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSingleSmartShieldGetResponseResultRegionalTieredCacheValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSingleSmartShieldGetResponseResultSmartRouting {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSingleSmartShieldGetResponseResultSmartRoutingValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSingleSmartShieldGetResponseResultSmartRouting {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSingleSmartShieldGetResponseResultSmartRouting {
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
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSingleSmartShieldGetResponseResultSmartRoutingValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSingleSmartShieldGetResponseResultSmartRouting>
            for super::SmartshieldSingleSmartShieldGetResponseResultSmartRouting
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSingleSmartShieldGetResponseResultSmartRouting,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSingleSmartShieldGetResponseResultSmartRouting>
            for SmartshieldSingleSmartShieldGetResponseResultSmartRouting
        {
            fn from(
                value: super::SmartshieldSingleSmartShieldGetResponseResultSmartRouting,
            ) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSingleSmartShieldGetResponseResultSmartRoutingValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSingleSmartShieldGetResponseResultSmartRoutingValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSingleSmartShieldGetResponseResultSmartRoutingValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSingleSmartShieldGetResponseResultSmartTieredCache {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSingleSmartShieldGetResponseResultSmartTieredCacheValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSingleSmartShieldGetResponseResultSmartTieredCache {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSingleSmartShieldGetResponseResultSmartTieredCache {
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
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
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
                    ::std::option::Option<
                        super::SmartshieldSingleSmartShieldGetResponseResultSmartTieredCacheValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSingleSmartShieldGetResponseResultSmartTieredCache>
            for super::SmartshieldSingleSmartShieldGetResponseResultSmartTieredCache
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSingleSmartShieldGetResponseResultSmartTieredCache,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSingleSmartShieldGetResponseResultSmartTieredCacheValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSingleSmartShieldGetResponseResultSmartTieredCacheValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSingleSmartShieldGetResponseResultSmartTieredCacheValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSingleSmartShieldPatchResponse {
            errors: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SmartshieldMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::SmartshieldSmartShieldSettingsPatchResponse,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldSingleSmartShieldPatchResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SmartshieldSingleSmartShieldPatchResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SmartshieldSmartShieldSettingsPatchResponse>,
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

        impl ::std::convert::TryFrom<SmartshieldSingleSmartShieldPatchResponse>
            for super::SmartshieldSingleSmartShieldPatchResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSingleSmartShieldPatchResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSingleSmartShieldPatchResponse>
            for SmartshieldSingleSmartShieldPatchResponse
        {
            fn from(value: super::SmartshieldSingleSmartShieldPatchResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettings {
            cache_reserve: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSmartShieldSettingsCacheReserve>,
                ::std::string::String,
            >,
            regional_tiered_cache: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSmartShieldSettingsRegionalTieredCache>,
                ::std::string::String,
            >,
            smart_routing: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSmartShieldSettingsSmartRouting>,
                ::std::string::String,
            >,
            smart_tiered_cache: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSmartShieldSettingsSmartTieredCache>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettings {
            fn default() -> Self {
                Self {
                    cache_reserve: Ok(Default::default()),
                    regional_tiered_cache: Ok(Default::default()),
                    smart_routing: Ok(Default::default()),
                    smart_tiered_cache: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettings {
            pub fn cache_reserve<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldSmartShieldSettingsCacheReserve>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.cache_reserve = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cache_reserve: {e}"));
                self
            }
            pub fn regional_tiered_cache<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldSmartShieldSettingsRegionalTieredCache>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.regional_tiered_cache = value.try_into().map_err(|e| {
                    format!("error converting supplied value for regional_tiered_cache: {e}")
                });
                self
            }
            pub fn smart_routing<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldSmartShieldSettingsSmartRouting>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.smart_routing = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for smart_routing: {e}"));
                self
            }
            pub fn smart_tiered_cache<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldSmartShieldSettingsSmartTieredCache>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.smart_tiered_cache = value.try_into().map_err(|e| {
                    format!("error converting supplied value for smart_tiered_cache: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettings>
            for super::SmartshieldSmartShieldSettings
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettings,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cache_reserve: value.cache_reserve?,
                    regional_tiered_cache: value.regional_tiered_cache?,
                    smart_routing: value.smart_routing?,
                    smart_tiered_cache: value.smart_tiered_cache?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettings>
            for SmartshieldSmartShieldSettings
        {
            fn from(value: super::SmartshieldSmartShieldSettings) -> Self {
                Self {
                    cache_reserve: Ok(value.cache_reserve),
                    regional_tiered_cache: Ok(value.regional_tiered_cache),
                    smart_routing: Ok(value.smart_routing),
                    smart_tiered_cache: Ok(value.smart_tiered_cache),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsCacheReserve {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSmartShieldSettingsCacheReserveValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsCacheReserve {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsCacheReserve {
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
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldSmartShieldSettingsCacheReserveValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsCacheReserve>
            for super::SmartshieldSmartShieldSettingsCacheReserve
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsCacheReserve,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsCacheReserve>
            for SmartshieldSmartShieldSettingsCacheReserve
        {
            fn from(value: super::SmartshieldSmartShieldSettingsCacheReserve) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsCacheReserveValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsCacheReserveValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsCacheReserveValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldSmartShieldSettingsCacheReserveValue {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsGetResponse {
            cache_reserve: ::std::result::Result<
                super::SmartshieldSmartShieldSettingsGetResponseCacheReserve,
                ::std::string::String,
            >,
            healthchecks_count: ::std::result::Result<i64, ::std::string::String>,
            regional_tiered_cache: ::std::result::Result<
                super::SmartshieldSmartShieldSettingsGetResponseRegionalTieredCache,
                ::std::string::String,
            >,
            smart_routing: ::std::result::Result<
                super::SmartshieldSmartShieldSettingsGetResponseSmartRouting,
                ::std::string::String,
            >,
            smart_tiered_cache: ::std::result::Result<
                super::SmartshieldSmartShieldSettingsGetResponseSmartTieredCache,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsGetResponse {
            fn default() -> Self {
                Self {
                    cache_reserve: Err("no value supplied for cache_reserve".to_string()),
                    healthchecks_count: Err("no value supplied for healthchecks_count".to_string()),
                    regional_tiered_cache: Err(
                        "no value supplied for regional_tiered_cache".to_string()
                    ),
                    smart_routing: Err("no value supplied for smart_routing".to_string()),
                    smart_tiered_cache: Err("no value supplied for smart_tiered_cache".to_string()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsGetResponse {
            pub fn cache_reserve<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SmartshieldSmartShieldSettingsGetResponseCacheReserve,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.cache_reserve = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cache_reserve: {e}"));
                self
            }
            pub fn healthchecks_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.healthchecks_count = value.try_into().map_err(|e| {
                    format!("error converting supplied value for healthchecks_count: {e}")
                });
                self
            }
            pub fn regional_tiered_cache<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SmartshieldSmartShieldSettingsGetResponseRegionalTieredCache,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.regional_tiered_cache = value.try_into().map_err(|e| {
                    format!("error converting supplied value for regional_tiered_cache: {e}")
                });
                self
            }
            pub fn smart_routing<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SmartshieldSmartShieldSettingsGetResponseSmartRouting,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.smart_routing = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for smart_routing: {e}"));
                self
            }
            pub fn smart_tiered_cache<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SmartshieldSmartShieldSettingsGetResponseSmartTieredCache,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.smart_tiered_cache = value.try_into().map_err(|e| {
                    format!("error converting supplied value for smart_tiered_cache: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsGetResponse>
            for super::SmartshieldSmartShieldSettingsGetResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsGetResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cache_reserve: value.cache_reserve?,
                    healthchecks_count: value.healthchecks_count?,
                    regional_tiered_cache: value.regional_tiered_cache?,
                    smart_routing: value.smart_routing?,
                    smart_tiered_cache: value.smart_tiered_cache?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsGetResponse>
            for SmartshieldSmartShieldSettingsGetResponse
        {
            fn from(value: super::SmartshieldSmartShieldSettingsGetResponse) -> Self {
                Self {
                    cache_reserve: Ok(value.cache_reserve),
                    healthchecks_count: Ok(value.healthchecks_count),
                    regional_tiered_cache: Ok(value.regional_tiered_cache),
                    smart_routing: Ok(value.smart_routing),
                    smart_tiered_cache: Ok(value.smart_tiered_cache),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsGetResponseCacheReserve {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsGetResponseCacheReserveValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsGetResponseCacheReserve {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsGetResponseCacheReserve {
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
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsGetResponseCacheReserveValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsGetResponseCacheReserve>
            for super::SmartshieldSmartShieldSettingsGetResponseCacheReserve
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsGetResponseCacheReserve,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsGetResponseCacheReserve>
            for SmartshieldSmartShieldSettingsGetResponseCacheReserve
        {
            fn from(value: super::SmartshieldSmartShieldSettingsGetResponseCacheReserve) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsGetResponseCacheReserveValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsGetResponseCacheReserveValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsGetResponseCacheReserveValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldSmartShieldSettingsGetResponseCacheReserveValue {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsGetResponseRegionalTieredCache {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsGetResponseRegionalTieredCacheValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsGetResponseRegionalTieredCache {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsGetResponseRegionalTieredCache {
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
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsGetResponseRegionalTieredCacheValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsGetResponseRegionalTieredCache>
            for super::SmartshieldSmartShieldSettingsGetResponseRegionalTieredCache
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsGetResponseRegionalTieredCache,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsGetResponseRegionalTieredCacheValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsGetResponseRegionalTieredCacheValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsGetResponseRegionalTieredCacheValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsGetResponseSmartRouting {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsGetResponseSmartRoutingValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsGetResponseSmartRouting {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsGetResponseSmartRouting {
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
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsGetResponseSmartRoutingValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsGetResponseSmartRouting>
            for super::SmartshieldSmartShieldSettingsGetResponseSmartRouting
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsGetResponseSmartRouting,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsGetResponseSmartRouting>
            for SmartshieldSmartShieldSettingsGetResponseSmartRouting
        {
            fn from(value: super::SmartshieldSmartShieldSettingsGetResponseSmartRouting) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsGetResponseSmartRoutingValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsGetResponseSmartRoutingValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsGetResponseSmartRoutingValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldSmartShieldSettingsGetResponseSmartRoutingValue {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsGetResponseSmartTieredCache {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsGetResponseSmartTieredCacheValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsGetResponseSmartTieredCache {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsGetResponseSmartTieredCache {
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
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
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
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsGetResponseSmartTieredCacheValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsGetResponseSmartTieredCache>
            for super::SmartshieldSmartShieldSettingsGetResponseSmartTieredCache
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsGetResponseSmartTieredCache,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsGetResponseSmartTieredCache>
            for SmartshieldSmartShieldSettingsGetResponseSmartTieredCache
        {
            fn from(
                value: super::SmartshieldSmartShieldSettingsGetResponseSmartTieredCache,
            ) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsGetResponseSmartTieredCacheValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsGetResponseSmartTieredCacheValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsGetResponseSmartTieredCacheValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsPatchBodyCacheReserve {
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsPatchBodyCacheReserveValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsPatchBodyCacheReserve {
            fn default() -> Self {
                Self {
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsPatchBodyCacheReserve {
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsPatchBodyCacheReserveValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsPatchBodyCacheReserve>
            for super::SmartshieldSmartShieldSettingsPatchBodyCacheReserve
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsPatchBodyCacheReserve,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsPatchBodyCacheReserve>
            for SmartshieldSmartShieldSettingsPatchBodyCacheReserve
        {
            fn from(value: super::SmartshieldSmartShieldSettingsPatchBodyCacheReserve) -> Self {
                Self {
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsPatchBodyCacheReserveValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsPatchBodyCacheReserveValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsPatchBodyCacheReserveValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldSmartShieldSettingsPatchBodyCacheReserveValue {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache {
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCacheValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache {
            fn default() -> Self {
                Self {
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache {
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCacheValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache>
            for super::SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache>
            for SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache
        {
            fn from(
                value: super::SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache,
            ) -> Self {
                Self {
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCacheValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCacheValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCacheValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsPatchBodySmartRouting {
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsPatchBodySmartRoutingValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsPatchBodySmartRouting {
            fn default() -> Self {
                Self {
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsPatchBodySmartRouting {
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsPatchBodySmartRoutingValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsPatchBodySmartRouting>
            for super::SmartshieldSmartShieldSettingsPatchBodySmartRouting
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsPatchBodySmartRouting,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsPatchBodySmartRouting>
            for SmartshieldSmartShieldSettingsPatchBodySmartRouting
        {
            fn from(value: super::SmartshieldSmartShieldSettingsPatchBodySmartRouting) -> Self {
                Self {
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsPatchBodySmartRoutingValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsPatchBodySmartRoutingValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsPatchBodySmartRoutingValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldSmartShieldSettingsPatchBodySmartRoutingValue {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsPatchBodySmartTieredCache {
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsPatchBodySmartTieredCacheValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsPatchBodySmartTieredCache {
            fn default() -> Self {
                Self {
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsPatchBodySmartTieredCache {
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsPatchBodySmartTieredCacheValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsPatchBodySmartTieredCache>
            for super::SmartshieldSmartShieldSettingsPatchBodySmartTieredCache
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsPatchBodySmartTieredCache,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsPatchBodySmartTieredCache>
            for SmartshieldSmartShieldSettingsPatchBodySmartTieredCache
        {
            fn from(value: super::SmartshieldSmartShieldSettingsPatchBodySmartTieredCache) -> Self {
                Self {
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsPatchBodySmartTieredCacheValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsPatchBodySmartTieredCacheValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsPatchBodySmartTieredCacheValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsPatchResponse {
            cache_reserve: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            regional_tiered_cache:
                ::std::result::Result<::serde_json::Value, ::std::string::String>,
            smart_routing: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            smart_tiered_cache: ::std::result::Result<
                super::SmartshieldSmartShieldSettingsPatchResponseSmartTieredCache,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsPatchResponse {
            fn default() -> Self {
                Self {
                    cache_reserve: Err("no value supplied for cache_reserve".to_string()),
                    regional_tiered_cache: Err(
                        "no value supplied for regional_tiered_cache".to_string()
                    ),
                    smart_routing: Err("no value supplied for smart_routing".to_string()),
                    smart_tiered_cache: Err("no value supplied for smart_tiered_cache".to_string()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsPatchResponse {
            pub fn cache_reserve<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.cache_reserve = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cache_reserve: {e}"));
                self
            }
            pub fn regional_tiered_cache<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.regional_tiered_cache = value.try_into().map_err(|e| {
                    format!("error converting supplied value for regional_tiered_cache: {e}")
                });
                self
            }
            pub fn smart_routing<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.smart_routing = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for smart_routing: {e}"));
                self
            }
            pub fn smart_tiered_cache<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    super::SmartshieldSmartShieldSettingsPatchResponseSmartTieredCache,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.smart_tiered_cache = value.try_into().map_err(|e| {
                    format!("error converting supplied value for smart_tiered_cache: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsPatchResponse>
            for super::SmartshieldSmartShieldSettingsPatchResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsPatchResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cache_reserve: value.cache_reserve?,
                    regional_tiered_cache: value.regional_tiered_cache?,
                    smart_routing: value.smart_routing?,
                    smart_tiered_cache: value.smart_tiered_cache?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsPatchResponse>
            for SmartshieldSmartShieldSettingsPatchResponse
        {
            fn from(value: super::SmartshieldSmartShieldSettingsPatchResponse) -> Self {
                Self {
                    cache_reserve: Ok(value.cache_reserve),
                    regional_tiered_cache: Ok(value.regional_tiered_cache),
                    smart_routing: Ok(value.smart_routing),
                    smart_tiered_cache: Ok(value.smart_tiered_cache),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsPatchResponseSmartTieredCache {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsPatchResponseSmartTieredCacheValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsPatchResponseSmartTieredCache {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsPatchResponseSmartTieredCache {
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
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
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
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsPatchResponseSmartTieredCacheValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsPatchResponseSmartTieredCache>
            for super::SmartshieldSmartShieldSettingsPatchResponseSmartTieredCache
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsPatchResponseSmartTieredCache,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsPatchResponseSmartTieredCacheValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsPatchResponseSmartTieredCacheValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsPatchResponseSmartTieredCacheValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsRegionalTieredCache {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsRegionalTieredCacheValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsRegionalTieredCache {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsRegionalTieredCache {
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
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsRegionalTieredCacheValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsRegionalTieredCache>
            for super::SmartshieldSmartShieldSettingsRegionalTieredCache
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsRegionalTieredCache,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsRegionalTieredCache>
            for SmartshieldSmartShieldSettingsRegionalTieredCache
        {
            fn from(value: super::SmartshieldSmartShieldSettingsRegionalTieredCache) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsRegionalTieredCacheValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsRegionalTieredCacheValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsRegionalTieredCacheValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldSmartShieldSettingsRegionalTieredCacheValue {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsSmartRouting {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSmartShieldSettingsSmartRoutingValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsSmartRouting {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsSmartRouting {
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
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldSmartShieldSettingsSmartRoutingValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsSmartRouting>
            for super::SmartshieldSmartShieldSettingsSmartRouting
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsSmartRouting,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsSmartRouting>
            for SmartshieldSmartShieldSettingsSmartRouting
        {
            fn from(value: super::SmartshieldSmartShieldSettingsSmartRouting) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsSmartRoutingValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsSmartRoutingValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsSmartRoutingValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldSmartShieldSettingsSmartRoutingValue {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsSmartTieredCache {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSmartShieldSettingsSmartTieredCacheValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsSmartTieredCache {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsSmartTieredCache {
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
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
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
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsSmartTieredCacheValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsSmartTieredCache>
            for super::SmartshieldSmartShieldSettingsSmartTieredCache
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsSmartTieredCache,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsSmartTieredCache>
            for SmartshieldSmartShieldSettingsSmartTieredCache
        {
            fn from(value: super::SmartshieldSmartShieldSettingsSmartTieredCache) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldSmartShieldSettingsSmartTieredCacheValue {
        #[serde(rename = "on")]
        On,
        #[serde(rename = "off")]
        Off,
    }

    impl ::std::fmt::Display for SmartshieldSmartShieldSettingsSmartTieredCacheValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::On => f.write_str("on"),
                Self::Off => f.write_str("off"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldSmartShieldSettingsSmartTieredCacheValue {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "on" => Ok(Self::On),
                "off" => Ok(Self::Off),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldSmartShieldSettingsSmartTieredCacheValue {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    ///If suspended, no health checks are sent to the origin.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If suspended, no health checks are sent to the
    /// origin.",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldSuspended(pub bool);

    impl ::std::ops::Deref for SmartshieldSuspended {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldSuspended> for bool {
        fn from(value: SmartshieldSuspended) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for SmartshieldSuspended {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SmartshieldSuspended {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldSuspended {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SmartshieldSuspended {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SmartshieldSuspended {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Parameters specific to TCP health check.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Parameters specific to TCP health check.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "method": {
    ///      "description": "The TCP connection method to use for the health
    /// check.",
    ///      "type": "string",
    ///      "enum": [
    ///        "connection_established"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "port": {
    ///      "description": "Port number to connect to for the health check.
    /// Defaults to 80.",
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldTcpConfig(pub ::std::option::Option<SmartshieldTcpConfigInner>);

    impl ::std::ops::Deref for SmartshieldTcpConfig {
        type Target = ::std::option::Option<SmartshieldTcpConfigInner>;
        fn deref(&self) -> &::std::option::Option<SmartshieldTcpConfigInner> {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldTcpConfig>
        for ::std::option::Option<SmartshieldTcpConfigInner>
    {
        fn from(value: SmartshieldTcpConfig) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<SmartshieldTcpConfigInner>>
        for SmartshieldTcpConfig
    {
        fn from(value: ::std::option::Option<SmartshieldTcpConfigInner>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldTcpConfigInner {
            method: ::std::result::Result<
                ::std::option::Option<super::SmartshieldTcpConfigInnerMethod>,
                ::std::string::String,
            >,
            port: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for SmartshieldTcpConfigInner {
            fn default() -> Self {
                Self {
                    method: Ok(Default::default()),
                    port: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldTcpConfigInner {
            pub fn method<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SmartshieldTcpConfigInnerMethod>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.method = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for method: {e}"));
                self
            }
            pub fn port<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.port = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for port: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldTcpConfigInner> for super::SmartshieldTcpConfigInner {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldTcpConfigInner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    method: value.method?,
                    port: value.port?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldTcpConfigInner> for SmartshieldTcpConfigInner {
            fn from(value: super::SmartshieldTcpConfigInner) -> Self {
                Self {
                    method: Ok(value.method),
                    port: Ok(value.port),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SmartshieldTcpConfigInnerMethod {
        #[serde(rename = "connection_established")]
        ConnectionEstablished,
    }

    impl ::std::fmt::Display for SmartshieldTcpConfigInnerMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ConnectionEstablished => f.write_str("connection_established"),
            }
        }
    }

    impl ::std::str::FromStr for SmartshieldTcpConfigInnerMethod {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            match value {
                "connection_established" => Ok(Self::ConnectionEstablished),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldTcpConfigInnerMethod {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SmartshieldTcpConfigInnerMethod {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SmartshieldTcpConfigInnerMethod {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The timeout (in seconds) before marking the health check as failed.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The timeout (in seconds) before marking the health
    /// check as failed.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldTimeout(pub i64);

    impl ::std::ops::Deref for SmartshieldTimeout {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldTimeout> for i64 {
        fn from(value: SmartshieldTimeout) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for SmartshieldTimeout {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SmartshieldTimeout {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldTimeout {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SmartshieldTimeout {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SmartshieldTimeout {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`SmartshieldTimestamp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2014-01-01T05:20:00.12345Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SmartshieldTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for SmartshieldTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldTimestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: SmartshieldTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for SmartshieldTimestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SmartshieldTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SmartshieldTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SmartshieldTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
