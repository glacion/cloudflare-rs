use crate::waiting::types::*;

    ///Only available for the Waiting Room Advanced subscription. Additional
    /// hostname and path combinations to which this waiting room will be
    /// applied. There is an implied wildcard at the end of the path. The
    /// hostname and path combination must be unique to this and all other
    /// waiting rooms.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Only available for the Waiting Room Advanced
    /// subscription. Additional hostname and path combinations to which this
    /// waiting room will be applied. There is an implied wildcard at the end of
    /// the path. The hostname and path combination must be unique to this and
    /// all other waiting rooms.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "properties": {
    ///      "host": {
    ///        "description": "The hostname to which this waiting room will be applied (no wildcards). The hostname must be the primary domain, subdomain, or custom hostname (if using SSL for SaaS) of this zone. Please do not include the scheme (http:// or https://).",
    ///        "examples": [
    ///          "shop2.example.com"
    ///        ],
    ///        "type": "string",
    ///        "x-auditable": true
    ///      },
    ///      "path": {
    ///        "description": "Sets the path within the host to enable the
    /// waiting room on. The waiting room will be enabled for all subpaths as
    /// well. If there are two waiting rooms on the same subpath, the waiting
    /// room for the most specific path will be chosen. Wildcards and query
    /// parameters are not supported.",
    ///        "examples": [
    ///          "/shop2/checkout"
    ///        ],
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
    pub struct WaitingroomAdditionalRoutes(pub ::std::vec::Vec<WaitingroomAdditionalRoutesItem>);

    impl ::std::ops::Deref for WaitingroomAdditionalRoutes {
        type Target = ::std::vec::Vec<WaitingroomAdditionalRoutesItem>;
        fn deref(&self) -> &::std::vec::Vec<WaitingroomAdditionalRoutesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomAdditionalRoutes>
        for ::std::vec::Vec<WaitingroomAdditionalRoutesItem>
    {
        fn from(value: WaitingroomAdditionalRoutes) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<WaitingroomAdditionalRoutesItem>>
        for WaitingroomAdditionalRoutes
    {
        fn from(value: ::std::vec::Vec<WaitingroomAdditionalRoutesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomAdditionalRoutesItem {
            host: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            path: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomAdditionalRoutesItem {
            fn default() -> Self {
                Self {
                    host: Ok(Default::default()),
                    path: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomAdditionalRoutesItem {
            pub fn host<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.host = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for host: {e}"));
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
        }

        impl ::std::convert::TryFrom<WaitingroomAdditionalRoutesItem>
            for super::WaitingroomAdditionalRoutesItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomAdditionalRoutesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    host: value.host?,
                    path: value.path?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomAdditionalRoutesItem>
            for WaitingroomAdditionalRoutesItem
        {
            fn from(value: super::WaitingroomAdditionalRoutesItem) -> Self {
                Self {
                    host: Ok(value.host),
                    path: Ok(value.path),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomApiResponseCollection {
            errors: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::WaitingroomApiResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomApiResponseCollectionResultInfo>,
                >,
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

        impl ::std::convert::TryFrom<WaitingroomApiResponseCollection>
            for super::WaitingroomApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomApiResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomApiResponseCollection>
            for WaitingroomApiResponseCollection
        {
            fn from(value: super::WaitingroomApiResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomApiResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomApiResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomApiResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<WaitingroomApiResponseCollectionResultInfo>
            for super::WaitingroomApiResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomApiResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomApiResponseCollectionResultInfo>
            for WaitingroomApiResponseCollectionResultInfo
        {
            fn from(value: super::WaitingroomApiResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomApiResponseCommon {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            success: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomApiResponseCommon> for super::WaitingroomApiResponseCommon {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomApiResponseCommon> for WaitingroomApiResponseCommon {
            fn from(value: super::WaitingroomApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::WaitingroomApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::WaitingroomApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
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

        impl ::std::convert::TryFrom<WaitingroomApiResponseCommonFailure>
            for super::WaitingroomApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomApiResponseCommonFailure>
            for WaitingroomApiResponseCommonFailure
        {
            fn from(value: super::WaitingroomApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::WaitingroomApiResponseCommonFailureErrorsItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomApiResponseCommonFailureErrorsItem {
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
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::WaitingroomApiResponseCommonFailureErrorsItemSource,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomApiResponseCommonFailureErrorsItem>
            for super::WaitingroomApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomApiResponseCommonFailureErrorsItem>
            for WaitingroomApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::WaitingroomApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomApiResponseCommonFailureErrorsItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomApiResponseCommonFailureErrorsItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomApiResponseCommonFailureErrorsItemSource {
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

        impl ::std::convert::TryFrom<WaitingroomApiResponseCommonFailureErrorsItemSource>
            for super::WaitingroomApiResponseCommonFailureErrorsItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomApiResponseCommonFailureErrorsItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomApiResponseCommonFailureErrorsItemSource>
            for WaitingroomApiResponseCommonFailureErrorsItemSource
        {
            fn from(value: super::WaitingroomApiResponseCommonFailureErrorsItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomApiResponseSingle {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result: ::std::result::Result<
                super::WaitingroomApiResponseSingleResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomApiResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomApiResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomApiResponseSingleResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomApiResponseSingle> for super::WaitingroomApiResponseSingle {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomApiResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomApiResponseSingle> for WaitingroomApiResponseSingle {
            fn from(value: super::WaitingroomApiResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///`WaitingroomApiResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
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
    pub enum WaitingroomApiResponseSingleResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        String(::std::string::String),
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomCookieAttributes {
            samesite: ::std::result::Result<
                ::std::option::Option<super::WaitingroomCookieAttributesSamesite>,
                ::std::string::String,
            >,
            secure: ::std::result::Result<
                ::std::option::Option<super::WaitingroomCookieAttributesSecure>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomCookieAttributes {
            fn default() -> Self {
                Self {
                    samesite: Ok(Default::default()),
                    secure: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomCookieAttributes {
            pub fn samesite<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomCookieAttributesSamesite>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.samesite = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for samesite: {e}"));
                self
            }
            pub fn secure<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomCookieAttributesSecure>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.secure = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for secure: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomCookieAttributes> for super::WaitingroomCookieAttributes {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomCookieAttributes,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    samesite: value.samesite?,
                    secure: value.secure?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomCookieAttributes> for WaitingroomCookieAttributes {
            fn from(value: super::WaitingroomCookieAttributes) -> Self {
                Self {
                    samesite: Ok(value.samesite),
                    secure: Ok(value.secure),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum WaitingroomCookieAttributesSamesite {
        #[serde(rename = "auto")]
        Auto,
        #[serde(rename = "lax")]
        Lax,
        #[serde(rename = "none")]
        None,
        #[serde(rename = "strict")]
        Strict,
    }

    impl ::std::fmt::Display for WaitingroomCookieAttributesSamesite {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Auto => f.write_str("auto"),
                Self::Lax => f.write_str("lax"),
                Self::None => f.write_str("none"),
                Self::Strict => f.write_str("strict"),
            }
        }
    }

    impl ::std::str::FromStr for WaitingroomCookieAttributesSamesite {
        type Err = crate::waiting::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            match value {
                "auto" => Ok(Self::Auto),
                "lax" => Ok(Self::Lax),
                "none" => Ok(Self::None),
                "strict" => Ok(Self::Strict),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomCookieAttributesSamesite {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WaitingroomCookieAttributesSamesite {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WaitingroomCookieAttributesSamesite {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomCreateRule {
            action: ::std::result::Result<super::WaitingroomRuleAction, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRuleDescription>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRuleEnabled>,
                ::std::string::String,
            >,
            expression:
                ::std::result::Result<super::WaitingroomRuleExpression, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomCreateRule {
            fn default() -> Self {
                Self {
                    action: Err("no value supplied for action".to_string()),
                    description: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    expression: Err("no value supplied for expression".to_string()),
                }
            }
        }

        impl WaitingroomCreateRule {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomRuleAction>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomRuleDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomRuleEnabled>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn expression<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomRuleExpression>,
                T::Error: ::std::fmt::Display,
            {
                self.expression = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expression: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomCreateRule> for super::WaitingroomCreateRule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomCreateRule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                    description: value.description?,
                    enabled: value.enabled?,
                    expression: value.expression?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomCreateRule> for WaitingroomCreateRule {
            fn from(value: super::WaitingroomCreateRule) -> Self {
                Self {
                    action: Ok(value.action),
                    description: Ok(value.description),
                    enabled: Ok(value.enabled),
                    expression: Ok(value.expression),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomCustomPageHtml(pub ::std::string::String);

    impl ::std::ops::Deref for WaitingroomCustomPageHtml {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomCustomPageHtml> for ::std::string::String {
        fn from(value: WaitingroomCustomPageHtml) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for WaitingroomCustomPageHtml {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomCustomPageHtml {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for WaitingroomCustomPageHtml {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Only available for the Waiting Room Advanced subscription. Disables
    /// automatic renewal of session cookies. If `true`, an accepted user will
    /// have session_duration minutes to browse the site. After that, they will
    /// have to go through the waiting room again. If `false`, a user's session
    /// cookie will be automatically renewed on every request.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Only available for the Waiting Room Advanced
    /// subscription. Disables automatic renewal of session cookies. If `true`,
    /// an accepted user will have session_duration minutes to browse the site.
    /// After that, they will have to go through the waiting room again. If
    /// `false`, a user's session cookie will be automatically renewed on every
    /// request.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomDisableSessionRenewal(pub bool);

    impl ::std::ops::Deref for WaitingroomDisableSessionRenewal {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomDisableSessionRenewal> for bool {
        fn from(value: WaitingroomDisableSessionRenewal) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for WaitingroomDisableSessionRenewal {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomDisableSessionRenewal {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomDisableSessionRenewal {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomDisableSessionRenewal {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomDisableSessionRenewal {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///A list of enabled origin commands.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A list of enabled origin commands.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string",
    ///    "enum": [
    ///      "revoke"
    ///    ],
    ///    "uniqueItems": true,
    ///    "x-auditable": true
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEnabledOriginCommands(
        pub ::std::vec::Vec<WaitingroomEnabledOriginCommandsItem>,
    );

    impl ::std::ops::Deref for WaitingroomEnabledOriginCommands {
        type Target = ::std::vec::Vec<WaitingroomEnabledOriginCommandsItem>;
        fn deref(&self) -> &::std::vec::Vec<WaitingroomEnabledOriginCommandsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEnabledOriginCommands>
        for ::std::vec::Vec<WaitingroomEnabledOriginCommandsItem>
    {
        fn from(value: WaitingroomEnabledOriginCommands) -> Self {
            value.0
        }
    }

    ///`WaitingroomEstimatedQueuedUsers`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEstimatedQueuedUsers(pub i64);

    impl ::std::ops::Deref for WaitingroomEstimatedQueuedUsers {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEstimatedQueuedUsers> for i64 {
        fn from(value: WaitingroomEstimatedQueuedUsers) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for WaitingroomEstimatedQueuedUsers {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomEstimatedQueuedUsers {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomEstimatedQueuedUsers {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomEstimatedQueuedUsers {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomEstimatedQueuedUsers {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`WaitingroomEstimatedTotalActiveUsers`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEstimatedTotalActiveUsers(pub i64);

    impl ::std::ops::Deref for WaitingroomEstimatedTotalActiveUsers {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEstimatedTotalActiveUsers> for i64 {
        fn from(value: WaitingroomEstimatedTotalActiveUsers) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for WaitingroomEstimatedTotalActiveUsers {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomEstimatedTotalActiveUsers {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomEstimatedTotalActiveUsers {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomEstimatedTotalActiveUsers {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomEstimatedTotalActiveUsers {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///If set, the event will override the waiting room's `custom_page_html`
    /// property while it is active. If null, the event will inherit it.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If set, the event will override the waiting room's
    /// `custom_page_html` property while it is active. If null, the event will
    /// inherit it.",
    ///  "examples": [
    ///    "{{#waitTimeKnown}} {{waitTime}} mins {{/waitTimeKnown}}
    /// {{^waitTimeKnown}} Event is prequeueing / Queue all enabled
    /// {{/waitTimeKnown}}"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventCustomPageHtml(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for WaitingroomEventCustomPageHtml {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventCustomPageHtml>
        for ::std::option::Option<::std::string::String>
    {
        fn from(value: WaitingroomEventCustomPageHtml) -> Self {
            value.0
        }
    }

    ///`WaitingroomEventDetailsDisableSessionRenewal`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventDetailsDisableSessionRenewal(pub bool);

    impl ::std::ops::Deref for WaitingroomEventDetailsDisableSessionRenewal {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventDetailsDisableSessionRenewal> for bool {
        fn from(value: WaitingroomEventDetailsDisableSessionRenewal) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for WaitingroomEventDetailsDisableSessionRenewal {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomEventDetailsDisableSessionRenewal {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomEventDetailsDisableSessionRenewal {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomEventDetailsDisableSessionRenewal {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomEventDetailsDisableSessionRenewal {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`WaitingroomEventDetailsNewUsersPerMinute`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventDetailsNewUsersPerMinute(pub i64);

    impl ::std::ops::Deref for WaitingroomEventDetailsNewUsersPerMinute {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventDetailsNewUsersPerMinute> for i64 {
        fn from(value: WaitingroomEventDetailsNewUsersPerMinute) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for WaitingroomEventDetailsNewUsersPerMinute {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomEventDetailsNewUsersPerMinute {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomEventDetailsNewUsersPerMinute {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomEventDetailsNewUsersPerMinute {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomEventDetailsNewUsersPerMinute {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomEventDetailsResponse {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result:
                ::std::result::Result<super::WaitingroomEventDetailsResult, ::std::string::String>,
            success: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomEventDetailsResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomEventDetailsResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomEventDetailsResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomEventDetailsResponse>
            for super::WaitingroomEventDetailsResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomEventDetailsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomEventDetailsResponse>
            for WaitingroomEventDetailsResponse
        {
            fn from(value: super::WaitingroomEventDetailsResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomEventDetailsResult {
            created_on: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTimestamp>,
                ::std::string::String,
            >,
            custom_page_html: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDetailsCustomPageHtml>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDescription>,
                ::std::string::String,
            >,
            disable_session_renewal: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDetailsDisableSessionRenewal>,
                ::std::string::String,
            >,
            event_end_time: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventEndTime>,
                ::std::string::String,
            >,
            event_start_time: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventStartTime>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventId>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTimestamp>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventName>,
                ::std::string::String,
            >,
            new_users_per_minute: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDetailsNewUsersPerMinute>,
                ::std::string::String,
            >,
            prequeue_start_time: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventPrequeueStartTime>,
                ::std::string::String,
            >,
            queueing_method: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDetailsQueueingMethod>,
                ::std::string::String,
            >,
            session_duration: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDetailsSessionDuration>,
                ::std::string::String,
            >,
            shuffle_at_event_start: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventShuffleAtEventStart>,
                ::std::string::String,
            >,
            suspended: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventSuspended>,
                ::std::string::String,
            >,
            total_active_users: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDetailsTotalActiveUsers>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomEventDetailsResult {
            fn default() -> Self {
                Self {
                    created_on: Ok(Default::default()),
                    custom_page_html: Ok(Default::default()),
                    description: Ok(Default::default()),
                    disable_session_renewal: Ok(Default::default()),
                    event_end_time: Ok(Default::default()),
                    event_start_time: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    name: Ok(Default::default()),
                    new_users_per_minute: Ok(Default::default()),
                    prequeue_start_time: Ok(Default::default()),
                    queueing_method: Ok(Default::default()),
                    session_duration: Ok(Default::default()),
                    shuffle_at_event_start: Ok(Default::default()),
                    suspended: Ok(Default::default()),
                    total_active_users: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomEventDetailsResult {
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn custom_page_html<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventDetailsCustomPageHtml>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_page_html = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_page_html: {e}")
                });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventDescription>,
                >,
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
                    ::std::option::Option<super::WaitingroomEventDetailsDisableSessionRenewal>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.disable_session_renewal = value.try_into().map_err(|e| {
                    format!("error converting supplied value for disable_session_renewal: {e}")
                });
                self
            }
            pub fn event_end_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventEndTime>>,
                T::Error: ::std::fmt::Display,
            {
                self.event_end_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for event_end_time: {e}")
                });
                self
            }
            pub fn event_start_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventStartTime>>,
                T::Error: ::std::fmt::Display,
            {
                self.event_start_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for event_start_time: {e}")
                });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn new_users_per_minute<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventDetailsNewUsersPerMinute>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.new_users_per_minute = value.try_into().map_err(|e| {
                    format!("error converting supplied value for new_users_per_minute: {e}")
                });
                self
            }
            pub fn prequeue_start_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventPrequeueStartTime>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.prequeue_start_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for prequeue_start_time: {e}")
                });
                self
            }
            pub fn queueing_method<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventDetailsQueueingMethod>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.queueing_method = value.try_into().map_err(|e| {
                    format!("error converting supplied value for queueing_method: {e}")
                });
                self
            }
            pub fn session_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventDetailsSessionDuration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.session_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for session_duration: {e}")
                });
                self
            }
            pub fn shuffle_at_event_start<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventShuffleAtEventStart>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.shuffle_at_event_start = value.try_into().map_err(|e| {
                    format!("error converting supplied value for shuffle_at_event_start: {e}")
                });
                self
            }
            pub fn suspended<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventSuspended>>,
                T::Error: ::std::fmt::Display,
            {
                self.suspended = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for suspended: {e}"));
                self
            }
            pub fn total_active_users<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventDetailsTotalActiveUsers>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.total_active_users = value.try_into().map_err(|e| {
                    format!("error converting supplied value for total_active_users: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomEventDetailsResult>
            for super::WaitingroomEventDetailsResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomEventDetailsResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_on: value.created_on?,
                    custom_page_html: value.custom_page_html?,
                    description: value.description?,
                    disable_session_renewal: value.disable_session_renewal?,
                    event_end_time: value.event_end_time?,
                    event_start_time: value.event_start_time?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    name: value.name?,
                    new_users_per_minute: value.new_users_per_minute?,
                    prequeue_start_time: value.prequeue_start_time?,
                    queueing_method: value.queueing_method?,
                    session_duration: value.session_duration?,
                    shuffle_at_event_start: value.shuffle_at_event_start?,
                    suspended: value.suspended?,
                    total_active_users: value.total_active_users?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomEventDetailsResult> for WaitingroomEventDetailsResult {
            fn from(value: super::WaitingroomEventDetailsResult) -> Self {
                Self {
                    created_on: Ok(value.created_on),
                    custom_page_html: Ok(value.custom_page_html),
                    description: Ok(value.description),
                    disable_session_renewal: Ok(value.disable_session_renewal),
                    event_end_time: Ok(value.event_end_time),
                    event_start_time: Ok(value.event_start_time),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    name: Ok(value.name),
                    new_users_per_minute: Ok(value.new_users_per_minute),
                    prequeue_start_time: Ok(value.prequeue_start_time),
                    queueing_method: Ok(value.queueing_method),
                    session_duration: Ok(value.session_duration),
                    shuffle_at_event_start: Ok(value.shuffle_at_event_start),
                    suspended: Ok(value.suspended),
                    total_active_users: Ok(value.total_active_users),
                }
            }
        }

    ///`WaitingroomEventDetailsSessionDuration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventDetailsSessionDuration(pub i64);

    impl ::std::ops::Deref for WaitingroomEventDetailsSessionDuration {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventDetailsSessionDuration> for i64 {
        fn from(value: WaitingroomEventDetailsSessionDuration) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for WaitingroomEventDetailsSessionDuration {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomEventDetailsSessionDuration {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomEventDetailsSessionDuration {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomEventDetailsSessionDuration {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomEventDetailsSessionDuration {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`WaitingroomEventDetailsTotalActiveUsers`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventDetailsTotalActiveUsers(pub i64);

    impl ::std::ops::Deref for WaitingroomEventDetailsTotalActiveUsers {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventDetailsTotalActiveUsers> for i64 {
        fn from(value: WaitingroomEventDetailsTotalActiveUsers) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for WaitingroomEventDetailsTotalActiveUsers {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomEventDetailsTotalActiveUsers {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomEventDetailsTotalActiveUsers {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomEventDetailsTotalActiveUsers {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomEventDetailsTotalActiveUsers {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///If set, the event will override the waiting room's
    /// `disable_session_renewal` property while it is active. If null, the
    /// event will inherit it.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If set, the event will override the waiting room's
    /// `disable_session_renewal` property while it is active. If null, the
    /// event will inherit it.",
    ///  "type": [
    ///    "boolean",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventDisableSessionRenewal(pub ::std::option::Option<bool>);

    impl ::std::ops::Deref for WaitingroomEventDisableSessionRenewal {
        type Target = ::std::option::Option<bool>;
        fn deref(&self) -> &::std::option::Option<bool> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventDisableSessionRenewal> for ::std::option::Option<bool> {
        fn from(value: WaitingroomEventDisableSessionRenewal) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<bool>> for WaitingroomEventDisableSessionRenewal {
        fn from(value: ::std::option::Option<bool>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomEventIdResponse {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result: ::std::result::Result<
                super::WaitingroomEventIdResponseResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomEventIdResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomEventIdResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomEventIdResponseResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomEventIdResponse> for super::WaitingroomEventIdResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomEventIdResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomEventIdResponse> for WaitingroomEventIdResponse {
            fn from(value: super::WaitingroomEventIdResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomEventIdResponseResult {
            id: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomEventIdResponseResult {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomEventIdResponseResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomEventIdResponseResult>
            for super::WaitingroomEventIdResponseResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomEventIdResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::WaitingroomEventIdResponseResult>
            for WaitingroomEventIdResponseResult
        {
            fn from(value: super::WaitingroomEventIdResponseResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventName(pub ::std::string::String);

    impl ::std::ops::Deref for WaitingroomEventName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventName> for ::std::string::String {
        fn from(value: WaitingroomEventName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for WaitingroomEventName {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomEventName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for WaitingroomEventName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///If set, the event will override the waiting room's
    /// `new_users_per_minute` property while it is active. If null, the event
    /// will inherit it. This can only be set if the event's
    /// `total_active_users` property is also set.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If set, the event will override the waiting room's
    /// `new_users_per_minute` property while it is active. If null, the event
    /// will inherit it. This can only be set if the event's
    /// `total_active_users` property is also set.",
    ///  "type": [
    ///    "integer",
    ///    "null"
    ///  ],
    ///  "maximum": 2147483647.0,
    ///  "minimum": 200.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventNewUsersPerMinute(pub ::std::option::Option<i64>);

    impl ::std::ops::Deref for WaitingroomEventNewUsersPerMinute {
        type Target = ::std::option::Option<i64>;
        fn deref(&self) -> &::std::option::Option<i64> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventNewUsersPerMinute> for ::std::option::Option<i64> {
        fn from(value: WaitingroomEventNewUsersPerMinute) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<i64>> for WaitingroomEventNewUsersPerMinute {
        fn from(value: ::std::option::Option<i64>) -> Self {
            Self(value)
        }
    }

    ///An ISO 8601 timestamp that marks when to begin queueing all users before
    /// the event starts. The prequeue must start at least five minutes before
    /// `event_start_time`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An ISO 8601 timestamp that marks when to begin queueing
    /// all users before the event starts. The prequeue must start at least five
    /// minutes before `event_start_time`.",
    ///  "examples": [
    ///    "2021-09-28T15:00:00.000Z"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventPrequeueStartTime(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for WaitingroomEventPrequeueStartTime {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventPrequeueStartTime>
        for ::std::option::Option<::std::string::String>
    {
        fn from(value: WaitingroomEventPrequeueStartTime) -> Self {
            value.0
        }
    }

    ///If set, the event will override the waiting room's `queueing_method`
    /// property while it is active. If null, the event will inherit it.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If set, the event will override the waiting room's
    /// `queueing_method` property while it is active. If null, the event will
    /// inherit it.",
    ///  "examples": [
    ///    "random"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventQueueingMethod(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for WaitingroomEventQueueingMethod {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventQueueingMethod>
        for ::std::option::Option<::std::string::String>
    {
        fn from(value: WaitingroomEventQueueingMethod) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomEventResponse {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result: ::std::result::Result<super::WaitingroomEventResult, ::std::string::String>,
            success: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomEventResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomEventResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomEventResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomEventResponse> for super::WaitingroomEventResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomEventResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomEventResponse> for WaitingroomEventResponse {
            fn from(value: super::WaitingroomEventResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomEventResponseCollection {
            errors: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::WaitingroomEventResult>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomEventResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomEventResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::WaitingroomEventResult>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventResponseCollectionResultInfo>,
                >,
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

        impl ::std::convert::TryFrom<WaitingroomEventResponseCollection>
            for super::WaitingroomEventResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomEventResponseCollection,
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

        impl ::std::convert::From<super::WaitingroomEventResponseCollection>
            for WaitingroomEventResponseCollection
        {
            fn from(value: super::WaitingroomEventResponseCollection) -> Self {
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
        pub struct WaitingroomEventResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomEventResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomEventResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<WaitingroomEventResponseCollectionResultInfo>
            for super::WaitingroomEventResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomEventResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomEventResponseCollectionResultInfo>
            for WaitingroomEventResponseCollectionResultInfo
        {
            fn from(value: super::WaitingroomEventResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomEventResult {
            created_on: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTimestamp>,
                ::std::string::String,
            >,
            custom_page_html: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventCustomPageHtml>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDescription>,
                ::std::string::String,
            >,
            disable_session_renewal: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDisableSessionRenewal>,
                ::std::string::String,
            >,
            event_end_time: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventEndTime>,
                ::std::string::String,
            >,
            event_start_time: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventStartTime>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventId>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTimestamp>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventName>,
                ::std::string::String,
            >,
            new_users_per_minute: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventNewUsersPerMinute>,
                ::std::string::String,
            >,
            prequeue_start_time: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventPrequeueStartTime>,
                ::std::string::String,
            >,
            queueing_method: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventQueueingMethod>,
                ::std::string::String,
            >,
            session_duration: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventSessionDuration>,
                ::std::string::String,
            >,
            shuffle_at_event_start: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventShuffleAtEventStart>,
                ::std::string::String,
            >,
            suspended: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventSuspended>,
                ::std::string::String,
            >,
            total_active_users: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventTotalActiveUsers>,
                ::std::string::String,
            >,
            turnstile_action: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventTurnstileAction>,
                ::std::string::String,
            >,
            turnstile_mode: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventTurnstileMode>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomEventResult {
            fn default() -> Self {
                Self {
                    created_on: Ok(Default::default()),
                    custom_page_html: Ok(Default::default()),
                    description: Ok(Default::default()),
                    disable_session_renewal: Ok(Default::default()),
                    event_end_time: Ok(Default::default()),
                    event_start_time: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    name: Ok(Default::default()),
                    new_users_per_minute: Ok(Default::default()),
                    prequeue_start_time: Ok(Default::default()),
                    queueing_method: Ok(Default::default()),
                    session_duration: Ok(Default::default()),
                    shuffle_at_event_start: Ok(Default::default()),
                    suspended: Ok(Default::default()),
                    total_active_users: Ok(Default::default()),
                    turnstile_action: Ok(Default::default()),
                    turnstile_mode: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomEventResult {
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn custom_page_html<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventCustomPageHtml>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_page_html = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_page_html: {e}")
                });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventDescription>,
                >,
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
                    ::std::option::Option<super::WaitingroomEventDisableSessionRenewal>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.disable_session_renewal = value.try_into().map_err(|e| {
                    format!("error converting supplied value for disable_session_renewal: {e}")
                });
                self
            }
            pub fn event_end_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventEndTime>>,
                T::Error: ::std::fmt::Display,
            {
                self.event_end_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for event_end_time: {e}")
                });
                self
            }
            pub fn event_start_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventStartTime>>,
                T::Error: ::std::fmt::Display,
            {
                self.event_start_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for event_start_time: {e}")
                });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn new_users_per_minute<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventNewUsersPerMinute>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.new_users_per_minute = value.try_into().map_err(|e| {
                    format!("error converting supplied value for new_users_per_minute: {e}")
                });
                self
            }
            pub fn prequeue_start_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventPrequeueStartTime>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.prequeue_start_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for prequeue_start_time: {e}")
                });
                self
            }
            pub fn queueing_method<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventQueueingMethod>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.queueing_method = value.try_into().map_err(|e| {
                    format!("error converting supplied value for queueing_method: {e}")
                });
                self
            }
            pub fn session_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventSessionDuration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.session_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for session_duration: {e}")
                });
                self
            }
            pub fn shuffle_at_event_start<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventShuffleAtEventStart>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.shuffle_at_event_start = value.try_into().map_err(|e| {
                    format!("error converting supplied value for shuffle_at_event_start: {e}")
                });
                self
            }
            pub fn suspended<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventSuspended>>,
                T::Error: ::std::fmt::Display,
            {
                self.suspended = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for suspended: {e}"));
                self
            }
            pub fn total_active_users<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventTotalActiveUsers>,
                >,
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
                    ::std::option::Option<super::WaitingroomEventTurnstileAction>,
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
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventTurnstileMode>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.turnstile_mode = value.try_into().map_err(|e| {
                    format!("error converting supplied value for turnstile_mode: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomEventResult> for super::WaitingroomEventResult {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomEventResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_on: value.created_on?,
                    custom_page_html: value.custom_page_html?,
                    description: value.description?,
                    disable_session_renewal: value.disable_session_renewal?,
                    event_end_time: value.event_end_time?,
                    event_start_time: value.event_start_time?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    name: value.name?,
                    new_users_per_minute: value.new_users_per_minute?,
                    prequeue_start_time: value.prequeue_start_time?,
                    queueing_method: value.queueing_method?,
                    session_duration: value.session_duration?,
                    shuffle_at_event_start: value.shuffle_at_event_start?,
                    suspended: value.suspended?,
                    total_active_users: value.total_active_users?,
                    turnstile_action: value.turnstile_action?,
                    turnstile_mode: value.turnstile_mode?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomEventResult> for WaitingroomEventResult {
            fn from(value: super::WaitingroomEventResult) -> Self {
                Self {
                    created_on: Ok(value.created_on),
                    custom_page_html: Ok(value.custom_page_html),
                    description: Ok(value.description),
                    disable_session_renewal: Ok(value.disable_session_renewal),
                    event_end_time: Ok(value.event_end_time),
                    event_start_time: Ok(value.event_start_time),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    name: Ok(value.name),
                    new_users_per_minute: Ok(value.new_users_per_minute),
                    prequeue_start_time: Ok(value.prequeue_start_time),
                    queueing_method: Ok(value.queueing_method),
                    session_duration: Ok(value.session_duration),
                    shuffle_at_event_start: Ok(value.shuffle_at_event_start),
                    suspended: Ok(value.suspended),
                    total_active_users: Ok(value.total_active_users),
                    turnstile_action: Ok(value.turnstile_action),
                    turnstile_mode: Ok(value.turnstile_mode),
                }
            }
        }

    ///If set, the event will override the waiting room's `session_duration`
    /// property while it is active. If null, the event will inherit it.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If set, the event will override the waiting room's
    /// `session_duration` property while it is active. If null, the event will
    /// inherit it.",
    ///  "type": [
    ///    "integer",
    ///    "null"
    ///  ],
    ///  "maximum": 30.0,
    ///  "minimum": 1.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventSessionDuration(pub ::std::option::Option<::std::num::NonZeroU64>);

    impl ::std::ops::Deref for WaitingroomEventSessionDuration {
        type Target = ::std::option::Option<::std::num::NonZeroU64>;
        fn deref(&self) -> &::std::option::Option<::std::num::NonZeroU64> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventSessionDuration>
        for ::std::option::Option<::std::num::NonZeroU64>
    {
        fn from(value: WaitingroomEventSessionDuration) -> Self {
            value.0
        }
    }

    ///If enabled, users in the prequeue will be shuffled randomly at the
    /// `event_start_time`. Requires that `prequeue_start_time` is not null.
    /// This is useful for situations when many users will join the event
    /// prequeue at the same time and you want to shuffle them to ensure
    /// fairness. Naturally, it makes the most sense to enable this feature when
    /// the `queueing_method` during the event respects ordering such as
    /// **fifo**, or else the shuffling may be unnecessary.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If enabled, users in the prequeue will be shuffled
    /// randomly at the `event_start_time`. Requires that `prequeue_start_time`
    /// is not null. This is useful for situations when many users will join the
    /// event prequeue at the same time and you want to shuffle them to ensure
    /// fairness. Naturally, it makes the most sense to enable this feature when
    /// the `queueing_method` during the event respects ordering such as
    /// **fifo**, or else the shuffling may be unnecessary.",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventShuffleAtEventStart(pub bool);

    impl ::std::ops::Deref for WaitingroomEventShuffleAtEventStart {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventShuffleAtEventStart> for bool {
        fn from(value: WaitingroomEventShuffleAtEventStart) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for WaitingroomEventShuffleAtEventStart {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomEventShuffleAtEventStart {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomEventShuffleAtEventStart {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomEventShuffleAtEventStart {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomEventShuffleAtEventStart {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Suspends or allows an event. If set to `true`, the event is ignored and
    /// traffic will be handled based on the waiting room configuration.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Suspends or allows an event. If set to `true`, the
    /// event is ignored and traffic will be handled based on the waiting room
    /// configuration.",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventSuspended(pub bool);

    impl ::std::ops::Deref for WaitingroomEventSuspended {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventSuspended> for bool {
        fn from(value: WaitingroomEventSuspended) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for WaitingroomEventSuspended {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomEventSuspended {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomEventSuspended {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomEventSuspended {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomEventSuspended {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///If set, the event will override the waiting room's `total_active_users`
    /// property while it is active. If null, the event will inherit it. This
    /// can only be set if the event's `new_users_per_minute` property is also
    /// set.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If set, the event will override the waiting room's
    /// `total_active_users` property while it is active. If null, the event
    /// will inherit it. This can only be set if the event's
    /// `new_users_per_minute` property is also set.",
    ///  "type": [
    ///    "integer",
    ///    "null"
    ///  ],
    ///  "maximum": 2147483647.0,
    ///  "minimum": 200.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventTotalActiveUsers(pub ::std::option::Option<i64>);

    impl ::std::ops::Deref for WaitingroomEventTotalActiveUsers {
        type Target = ::std::option::Option<i64>;
        fn deref(&self) -> &::std::option::Option<i64> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventTotalActiveUsers> for ::std::option::Option<i64> {
        fn from(value: WaitingroomEventTotalActiveUsers) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<i64>> for WaitingroomEventTotalActiveUsers {
        fn from(value: ::std::option::Option<i64>) -> Self {
            Self(value)
        }
    }

    ///If set, the event will override the waiting room's `turnstile_action`
    /// property while it is active. If null, the event will inherit it.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If set, the event will override the waiting room's
    /// `turnstile_action` property while it is active. If null, the event will
    /// inherit it.",
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "enum": [
    ///    "log",
    ///    "infinite_queue"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventTurnstileAction(
        pub ::std::option::Option<WaitingroomEventTurnstileActionInner>,
    );

    impl ::std::ops::Deref for WaitingroomEventTurnstileAction {
        type Target = ::std::option::Option<WaitingroomEventTurnstileActionInner>;
        fn deref(&self) -> &::std::option::Option<WaitingroomEventTurnstileActionInner> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventTurnstileAction>
        for ::std::option::Option<WaitingroomEventTurnstileActionInner>
    {
        fn from(value: WaitingroomEventTurnstileAction) -> Self {
            value.0
        }
    }

    ///If set, the event will override the waiting room's `turnstile_mode`
    /// property while it is active. If null, the event will inherit it.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If set, the event will override the waiting room's
    /// `turnstile_mode` property while it is active. If null, the event will
    /// inherit it.",
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "enum": [
    ///    "off",
    ///    "invisible",
    ///    "visible_non_interactive",
    ///    "visible_managed"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomEventTurnstileMode(
        pub ::std::option::Option<WaitingroomEventTurnstileModeInner>,
    );

    impl ::std::ops::Deref for WaitingroomEventTurnstileMode {
        type Target = ::std::option::Option<WaitingroomEventTurnstileModeInner>;
        fn deref(&self) -> &::std::option::Option<WaitingroomEventTurnstileModeInner> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomEventTurnstileMode>
        for ::std::option::Option<WaitingroomEventTurnstileModeInner>
    {
        fn from(value: WaitingroomEventTurnstileMode) -> Self {
            value.0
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

    ///Only available for the Waiting Room Advanced subscription. If `true`,
    /// requests to the waiting room with the header `Accept: application/json`
    /// will receive a JSON response object with information on the user's
    /// status in the waiting room as opposed to the configured static HTML
    /// page. This JSON response object has one property `cfWaitingRoom` which
    /// is an object containing the following fields:
    /// 1. `inWaitingRoom`: Boolean indicating if the user is in the waiting
    ///    room (always **true**).
    /// 2. `waitTimeKnown`: Boolean indicating if the current estimated wait
    ///    times are accurate. If **false**, they are not available.
    /// 3. `waitTime`: Valid only when `waitTimeKnown` is **true**. Integer
    ///    indicating the current estimated time in minutes the user will wait
    ///    in the waiting room. When `queueingMethod` is **random**, this is set
    ///    to `waitTime50Percentile`.
    /// 4. `waitTime25Percentile`: Valid only when `queueingMethod` is
    ///    **random** and `waitTimeKnown` is **true**. Integer indicating the
    ///    current estimated maximum wait time for the 25% of users that gain
    ///    entry the fastest (25th percentile).
    /// 5. `waitTime50Percentile`: Valid only when `queueingMethod` is
    ///    **random** and `waitTimeKnown` is **true**. Integer indicating the
    ///    current estimated maximum wait time for the 50% of users that gain
    ///    entry the fastest (50th percentile). In other words, half of the
    ///    queued users are expected to let into the origin website before
    ///    `waitTime50Percentile` and half are expected to be let in after it.
    /// 6. `waitTime75Percentile`: Valid only when `queueingMethod` is
    ///    **random** and `waitTimeKnown` is **true**. Integer indicating the
    ///    current estimated maximum wait time for the 75% of users that gain
    ///    entry the fastest (75th percentile).
    /// 7. `waitTimeFormatted`: String displaying the `waitTime` formatted in
    ///    English for users. If `waitTimeKnown` is **false**,
    ///    `waitTimeFormatted` will display **unavailable**.
    /// 8. `queueIsFull`: Boolean indicating if the waiting room's queue is
    ///    currently full and not accepting new users at the moment.
    /// 9. `queueAll`: Boolean indicating if all users will be queued in the
    ///    waiting room and no one will be let into the origin website.
    /// 10. `lastUpdated`: String displaying the timestamp as an ISO 8601 string
    ///     of the user's last attempt to leave the waiting room and be let into
    ///     the origin website. The user is able to make another attempt after
    ///     `refreshIntervalSeconds` past this time. If the user makes a request
    ///     too soon, it will be ignored and `lastUpdated` will not change.
    /// 11. `refreshIntervalSeconds`: Integer indicating the number of seconds
    ///     after `lastUpdated` until the user is able to make another attempt
    ///     to leave the waiting room and be let into the origin website. When
    ///     the `queueingMethod` is `reject`, there is no specified refresh time
    ///     —\_it will always be **zero**.
    /// 12. `queueingMethod`: The queueing method currently used by the waiting
    ///     room. It is either **fifo**, **random**, **passthrough**, or
    ///     **reject**.
    /// 13. `isFIFOQueue`: Boolean indicating if the waiting room uses a FIFO
    ///     (First-In-First-Out) queue.
    /// 14. `isRandomQueue`: Boolean indicating if the waiting room uses a
    ///     Random queue where users gain access randomly.
    /// 15. `isPassthroughQueue`: Boolean indicating if the waiting room uses a
    ///     passthrough queue. Keep in mind that when passthrough is enabled,
    ///     this JSON response will only exist when `queueAll` is **true** or
    ///     `isEventPrequeueing` is **true** because in all other cases requests
    ///     will go directly to the origin.
    /// 16. `isRejectQueue`: Boolean indicating if the waiting room uses a
    ///     reject queue.
    /// 17. `isEventActive`: Boolean indicating if an event is currently
    ///     occurring. Events are able to change a waiting room's behavior
    ///     during a specified period of time. For additional information, look
    ///     at the event properties `prequeue_start_time`, `event_start_time`,
    ///     and `event_end_time` in the documentation for creating waiting room
    ///     events. Events are considered active between these start and end
    ///     times, as well as during the prequeueing period if it exists.
    /// 18. `isEventPrequeueing`: Valid only when `isEventActive` is **true**.
    ///     Boolean indicating if an event is currently prequeueing users before
    ///     it starts.
    /// 19. `timeUntilEventStart`: Valid only when `isEventPrequeueing` is
    ///     **true**. Integer indicating the number of minutes until the event
    ///     starts.
    /// 20. `timeUntilEventStartFormatted`: String displaying the
    ///     `timeUntilEventStart` formatted in English for users. If
    ///     `isEventPrequeueing` is **false**, `timeUntilEventStartFormatted`
    ///     will display **unavailable**.
    /// 21. `timeUntilEventEnd`: Valid only when `isEventActive` is **true**.
    ///     Integer indicating the number of minutes until the event ends.
    /// 22. `timeUntilEventEndFormatted`: String displaying the
    ///     `timeUntilEventEnd` formatted in English for users. If
    ///     `isEventActive` is **false**, `timeUntilEventEndFormatted` will
    ///     display **unavailable**.
    /// 23. `shuffleAtEventStart`: Valid only when `isEventActive` is **true**.
    ///     Boolean indicating if the users in the prequeue are shuffled
    ///     randomly when the event starts.
    /// 24. `turnstile`: Empty when turnstile isn't enabled. String displaying
    ///     an html tag to display the Turnstile widget. Please add the
    ///     `{{{turnstile}}}` tag to the `custom_html` template to ensure the
    ///     Turnstile widget appears.
    /// 25. `infiniteQueue`: Boolean indicating whether the response is for a
    ///     user in the infinite queue.
    ///
    ///An example cURL to a waiting room could be:
    ///
    ///	curl -X GET "https://example.com/waitingroom" \
    ///		-H "Accept: application/json"
    ///
    ///If `json_response_enabled` is **true** and the request hits the waiting
    /// room, an example JSON response when `queueingMethod` is **fifo** and no
    /// event is active could be:
    ///
    ///	{
    ///		"cfWaitingRoom": {
    ///			"inWaitingRoom": true,
    ///			"waitTimeKnown": true,
    ///			"waitTime": 10,
    ///			"waitTime25Percentile": 0,
    ///			"waitTime50Percentile": 0,
    ///			"waitTime75Percentile": 0,
    ///			"waitTimeFormatted": "10 minutes",
    ///			"queueIsFull": false,
    ///			"queueAll": false,
    ///			"lastUpdated": "2020-08-03T23:46:00.000Z",
    ///			"refreshIntervalSeconds": 20,
    ///			"queueingMethod": "fifo",
    ///			"isFIFOQueue": true,
    ///			"isRandomQueue": false,
    ///			"isPassthroughQueue": false,
    ///			"isRejectQueue": false,
    ///			"isEventActive": false,
    ///			"isEventPrequeueing": false,
    ///			"timeUntilEventStart": 0,
    ///			"timeUntilEventStartFormatted": "unavailable",
    ///			"timeUntilEventEnd": 0,
    ///			"timeUntilEventEndFormatted": "unavailable",
    ///			"shuffleAtEventStart": false
    ///		}
    ///	}
    ///
    ///If `json_response_enabled` is **true** and the request hits the waiting
    /// room, an example JSON response when `queueingMethod` is **random** and
    /// an event is active could be:
    ///
    ///	{
    ///		"cfWaitingRoom": {
    ///			"inWaitingRoom": true,
    ///			"waitTimeKnown": true,
    ///			"waitTime": 10,
    ///			"waitTime25Percentile": 5,
    ///			"waitTime50Percentile": 10,
    ///			"waitTime75Percentile": 15,
    ///			"waitTimeFormatted": "5 minutes to 15 minutes",
    ///			"queueIsFull": false,
    ///			"queueAll": false,
    ///			"lastUpdated": "2020-08-03T23:46:00.000Z",
    ///			"refreshIntervalSeconds": 20,
    ///			"queueingMethod": "random",
    ///			"isFIFOQueue": false,
    ///			"isRandomQueue": true,
    ///			"isPassthroughQueue": false,
    ///			"isRejectQueue": false,
    ///			"isEventActive": true,
    ///			"isEventPrequeueing": false,
    ///			"timeUntilEventStart": 0,
    ///			"timeUntilEventStartFormatted": "unavailable",
    ///			"timeUntilEventEnd": 15,
    ///			"timeUntilEventEndFormatted": "15 minutes",
    ///			"shuffleAtEventStart": true
    ///		}
    ///	}
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Only available for the Waiting Room Advanced subscription. If `true`, requests to the waiting room with the header `Accept: application/json` will receive a JSON response object with information on the user's status in the waiting room as opposed to the configured static HTML page. This JSON response object has one property `cfWaitingRoom` which is an object containing the following fields:\n1. `inWaitingRoom`: Boolean indicating if the user is in the waiting room (always **true**).\n2. `waitTimeKnown`: Boolean indicating if the current estimated wait times are accurate. If **false**, they are not available.\n3. `waitTime`: Valid only when `waitTimeKnown` is **true**. Integer indicating the current estimated time in minutes the user will wait in the waiting room. When `queueingMethod` is **random**, this is set to `waitTime50Percentile`.\n4. `waitTime25Percentile`: Valid only when `queueingMethod` is **random** and `waitTimeKnown` is **true**. Integer indicating the current estimated maximum wait time for the 25% of users that gain entry the fastest (25th percentile).\n5. `waitTime50Percentile`: Valid only when `queueingMethod` is **random** and `waitTimeKnown` is **true**. Integer indicating the current estimated maximum wait time for the 50% of users that gain entry the fastest (50th percentile). In other words, half of the queued users are expected to let into the origin website before `waitTime50Percentile` and half are expected to be let in after it.\n6. `waitTime75Percentile`: Valid only when `queueingMethod` is **random** and `waitTimeKnown` is **true**. Integer indicating the current estimated maximum wait time for the 75% of users that gain entry the fastest (75th percentile).\n7. `waitTimeFormatted`: String displaying the `waitTime` formatted in English for users. If `waitTimeKnown` is **false**, `waitTimeFormatted` will display **unavailable**.\n8. `queueIsFull`: Boolean indicating if the waiting room's queue is currently full and not accepting new users at the moment.\n9. `queueAll`: Boolean indicating if all users will be queued in the waiting room and no one will be let into the origin website.\n10. `lastUpdated`: String displaying the timestamp as an ISO 8601 string of the user's last attempt to leave the waiting room and be let into the origin website. The user is able to make another attempt after `refreshIntervalSeconds` past this time. If the user makes a request too soon, it will be ignored and `lastUpdated` will not change.\n11. `refreshIntervalSeconds`: Integer indicating the number of seconds after `lastUpdated` until the user is able to make another attempt to leave the waiting room and be let into the origin website. When the `queueingMethod` is `reject`, there is no specified refresh time —\\_it will always be **zero**.\n12. `queueingMethod`: The queueing method currently used by the waiting room. It is either **fifo**, **random**, **passthrough**, or **reject**.\n13. `isFIFOQueue`: Boolean indicating if the waiting room uses a FIFO (First-In-First-Out) queue.\n14. `isRandomQueue`: Boolean indicating if the waiting room uses a Random queue where users gain access randomly.\n15. `isPassthroughQueue`: Boolean indicating if the waiting room uses a passthrough queue. Keep in mind that when passthrough is enabled, this JSON response will only exist when `queueAll` is **true** or `isEventPrequeueing` is **true** because in all other cases requests will go directly to the origin.\n16. `isRejectQueue`: Boolean indicating if the waiting room uses a reject queue.\n17. `isEventActive`: Boolean indicating if an event is currently occurring. Events are able to change a waiting room's behavior during a specified period of time. For additional information, look at the event properties `prequeue_start_time`, `event_start_time`, and `event_end_time` in the documentation for creating waiting room events. Events are considered active between these start and end times, as well as during the prequeueing period if it exists.\n18. `isEventPrequeueing`: Valid only when `isEventActive` is **true**. Boolean indicating if an event is currently prequeueing users before it starts.\n19. `timeUntilEventStart`: Valid only when `isEventPrequeueing` is **true**. Integer indicating the number of minutes until the event starts.\n20. `timeUntilEventStartFormatted`: String displaying the `timeUntilEventStart` formatted in English for users. If `isEventPrequeueing` is **false**, `timeUntilEventStartFormatted` will display **unavailable**.\n21. `timeUntilEventEnd`: Valid only when `isEventActive` is **true**. Integer indicating the number of minutes until the event ends.\n22. `timeUntilEventEndFormatted`: String displaying the `timeUntilEventEnd` formatted in English for users. If `isEventActive` is **false**, `timeUntilEventEndFormatted` will display **unavailable**.\n23. `shuffleAtEventStart`: Valid only when `isEventActive` is **true**. Boolean indicating if the users in the prequeue are shuffled randomly when the event starts.\n24. `turnstile`: Empty when turnstile isn't enabled. String displaying an html tag to display the Turnstile widget. Please add the `{{{turnstile}}}` tag to the `custom_html` template to ensure the Turnstile widget appears.\n25. `infiniteQueue`: Boolean indicating whether the response is for a user in the infinite queue.\n\nAn example cURL to a waiting room could be:\n\n\tcurl -X GET \"https://example.com/waitingroom\" \\\n\t\t-H \"Accept: application/json\"\n\nIf `json_response_enabled` is **true** and the request hits the waiting room, an example JSON response when `queueingMethod` is **fifo** and no event is active could be:\n\n\t{\n\t\t\"cfWaitingRoom\": {\n\t\t\t\"inWaitingRoom\": true,\n\t\t\t\"waitTimeKnown\": true,\n\t\t\t\"waitTime\": 10,\n\t\t\t\"waitTime25Percentile\": 0,\n\t\t\t\"waitTime50Percentile\": 0,\n\t\t\t\"waitTime75Percentile\": 0,\n\t\t\t\"waitTimeFormatted\": \"10 minutes\",\n\t\t\t\"queueIsFull\": false,\n\t\t\t\"queueAll\": false,\n\t\t\t\"lastUpdated\": \"2020-08-03T23:46:00.000Z\",\n\t\t\t\"refreshIntervalSeconds\": 20,\n\t\t\t\"queueingMethod\": \"fifo\",\n\t\t\t\"isFIFOQueue\": true,\n\t\t\t\"isRandomQueue\": false,\n\t\t\t\"isPassthroughQueue\": false,\n\t\t\t\"isRejectQueue\": false,\n\t\t\t\"isEventActive\": false,\n\t\t\t\"isEventPrequeueing\": false,\n\t\t\t\"timeUntilEventStart\": 0,\n\t\t\t\"timeUntilEventStartFormatted\": \"unavailable\",\n\t\t\t\"timeUntilEventEnd\": 0,\n\t\t\t\"timeUntilEventEndFormatted\": \"unavailable\",\n\t\t\t\"shuffleAtEventStart\": false\n\t\t}\n\t}\n\nIf `json_response_enabled` is **true** and the request hits the waiting room, an example JSON response when `queueingMethod` is **random** and an event is active could be:\n\n\t{\n\t\t\"cfWaitingRoom\": {\n\t\t\t\"inWaitingRoom\": true,\n\t\t\t\"waitTimeKnown\": true,\n\t\t\t\"waitTime\": 10,\n\t\t\t\"waitTime25Percentile\": 5,\n\t\t\t\"waitTime50Percentile\": 10,\n\t\t\t\"waitTime75Percentile\": 15,\n\t\t\t\"waitTimeFormatted\": \"5 minutes to 15 minutes\",\n\t\t\t\"queueIsFull\": false,\n\t\t\t\"queueAll\": false,\n\t\t\t\"lastUpdated\": \"2020-08-03T23:46:00.000Z\",\n\t\t\t\"refreshIntervalSeconds\": 20,\n\t\t\t\"queueingMethod\": \"random\",\n\t\t\t\"isFIFOQueue\": false,\n\t\t\t\"isRandomQueue\": true,\n\t\t\t\"isPassthroughQueue\": false,\n\t\t\t\"isRejectQueue\": false,\n\t\t\t\"isEventActive\": true,\n\t\t\t\"isEventPrequeueing\": false,\n\t\t\t\"timeUntilEventStart\": 0,\n\t\t\t\"timeUntilEventStartFormatted\": \"unavailable\",\n\t\t\t\"timeUntilEventEnd\": 15,\n\t\t\t\"timeUntilEventEndFormatted\": \"15 minutes\",\n\t\t\t\"shuffleAtEventStart\": true\n\t\t}\n\t}",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomJsonResponseEnabled(pub bool);

    impl ::std::ops::Deref for WaitingroomJsonResponseEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomJsonResponseEnabled> for bool {
        fn from(value: WaitingroomJsonResponseEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for WaitingroomJsonResponseEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomJsonResponseEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomJsonResponseEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomJsonResponseEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomJsonResponseEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`WaitingroomMaxEstimatedTimeMinutes`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomMaxEstimatedTimeMinutes(pub i64);

    impl ::std::ops::Deref for WaitingroomMaxEstimatedTimeMinutes {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomMaxEstimatedTimeMinutes> for i64 {
        fn from(value: WaitingroomMaxEstimatedTimeMinutes) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for WaitingroomMaxEstimatedTimeMinutes {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomMaxEstimatedTimeMinutes {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomMaxEstimatedTimeMinutes {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomMaxEstimatedTimeMinutes {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomMaxEstimatedTimeMinutes {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`WaitingroomMessages`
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
    ///      "documentation_url": {
    ///        "type": "string"
    ///      },
    ///      "message": {
    ///        "type": "string"
    ///      },
    ///      "source": {
    ///        "type": "object",
    ///        "properties": {
    ///          "pointer": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomMessages(pub ::std::vec::Vec<WaitingroomMessagesItem>);

    impl ::std::ops::Deref for WaitingroomMessages {
        type Target = ::std::vec::Vec<WaitingroomMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<WaitingroomMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomMessages> for ::std::vec::Vec<WaitingroomMessagesItem> {
        fn from(value: WaitingroomMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<WaitingroomMessagesItem>> for WaitingroomMessages {
        fn from(value: ::std::vec::Vec<WaitingroomMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::WaitingroomMessagesItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomMessagesItem {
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
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomMessagesItemSource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomMessagesItem> for super::WaitingroomMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomMessagesItem> for WaitingroomMessagesItem {
            fn from(value: super::WaitingroomMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomMessagesItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomMessagesItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomMessagesItemSource {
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

        impl ::std::convert::TryFrom<WaitingroomMessagesItemSource>
            for super::WaitingroomMessagesItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomMessagesItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomMessagesItemSource> for WaitingroomMessagesItemSource {
            fn from(value: super::WaitingroomMessagesItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomName(pub ::std::string::String);

    impl ::std::ops::Deref for WaitingroomName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomName> for ::std::string::String {
        fn from(value: WaitingroomName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for WaitingroomName {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomName {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for WaitingroomName {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Sets the number of new users that will be let into the route every
    /// minute. This value is used as baseline for the number of users that are
    /// let in per minute. So it is possible that there is a little more or
    /// little less traffic coming to the route based on the traffic patterns at
    /// that time around the world.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Sets the number of new users that will be let into the
    /// route every minute. This value is used as baseline for the number of
    /// users that are let in per minute. So it is possible that there is a
    /// little more or little less traffic coming to the route based on the
    /// traffic patterns at that time around the world.",
    ///  "type": "integer",
    ///  "maximum": 2147483647.0,
    ///  "minimum": 200.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomNewUsersPerMinute(pub i64);

    impl ::std::ops::Deref for WaitingroomNewUsersPerMinute {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomNewUsersPerMinute> for i64 {
        fn from(value: WaitingroomNewUsersPerMinute) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for WaitingroomNewUsersPerMinute {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomNewUsersPerMinute {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomNewUsersPerMinute {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomNewUsersPerMinute {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomNewUsersPerMinute {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///An ISO 8601 timestamp that marks when the next event will begin
    /// queueing.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An ISO 8601 timestamp that marks when the next event
    /// will begin queueing.",
    ///  "examples": [
    ///    "2021-09-28T15:00:00.000Z"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomNextEventPrequeueStartTime(
        pub ::std::option::Option<::std::string::String>,
    );

    impl ::std::ops::Deref for WaitingroomNextEventPrequeueStartTime {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomNextEventPrequeueStartTime>
        for ::std::option::Option<::std::string::String>
    {
        fn from(value: WaitingroomNextEventPrequeueStartTime) -> Self {
            value.0
        }
    }

    ///An ISO 8601 timestamp that marks when the next event will start.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An ISO 8601 timestamp that marks when the next event
    /// will start.",
    ///  "examples": [
    ///    "2021-09-28T15:00:00.000Z"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomNextEventStartTime(pub ::std::option::Option<::std::string::String>);

    impl ::std::ops::Deref for WaitingroomNextEventStartTime {
        type Target = ::std::option::Option<::std::string::String>;
        fn deref(&self) -> &::std::option::Option<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomNextEventStartTime>
        for ::std::option::Option<::std::string::String>
    {
        fn from(value: WaitingroomNextEventStartTime) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomPatchRule {
            action: ::std::result::Result<super::WaitingroomRuleAction, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRuleDescription>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRuleEnabled>,
                ::std::string::String,
            >,
            expression:
                ::std::result::Result<super::WaitingroomRuleExpression, ::std::string::String>,
            position: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRulePosition>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomPatchRule {
            fn default() -> Self {
                Self {
                    action: Err("no value supplied for action".to_string()),
                    description: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    expression: Err("no value supplied for expression".to_string()),
                    position: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomPatchRule {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomRuleAction>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomRuleDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomRuleEnabled>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn expression<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomRuleExpression>,
                T::Error: ::std::fmt::Display,
            {
                self.expression = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expression: {e}"));
                self
            }
            pub fn position<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomRulePosition>>,
                T::Error: ::std::fmt::Display,
            {
                self.position = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for position: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomPatchRule> for super::WaitingroomPatchRule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomPatchRule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                    description: value.description?,
                    enabled: value.enabled?,
                    expression: value.expression?,
                    position: value.position?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomPatchRule> for WaitingroomPatchRule {
            fn from(value: super::WaitingroomPatchRule) -> Self {
                Self {
                    action: Ok(value.action),
                    description: Ok(value.description),
                    enabled: Ok(value.enabled),
                    expression: Ok(value.expression),
                    position: Ok(value.position),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomPath(pub ::std::string::String);

    impl ::std::ops::Deref for WaitingroomPath {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomPath> for ::std::string::String {
        fn from(value: WaitingroomPath) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for WaitingroomPath {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomPath {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for WaitingroomPath {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomPreviewResponse {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result: ::std::result::Result<
                super::WaitingroomPreviewResponseResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomPreviewResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomPreviewResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomPreviewResponseResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomPreviewResponse> for super::WaitingroomPreviewResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomPreviewResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomPreviewResponse> for WaitingroomPreviewResponse {
            fn from(value: super::WaitingroomPreviewResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomPreviewResponseResult {
            preview_url: ::std::result::Result<
                ::std::option::Option<super::WaitingroomPreviewUrl>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomPreviewResponseResult {
            fn default() -> Self {
                Self {
                    preview_url: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomPreviewResponseResult {
            pub fn preview_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomPreviewUrl>>,
                T::Error: ::std::fmt::Display,
            {
                self.preview_url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for preview_url: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomPreviewResponseResult>
            for super::WaitingroomPreviewResponseResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomPreviewResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    preview_url: value.preview_url?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomPreviewResponseResult>
            for WaitingroomPreviewResponseResult
        {
            fn from(value: super::WaitingroomPreviewResponseResult) -> Self {
                Self {
                    preview_url: Ok(value.preview_url),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomPreviewUrl(pub ::std::string::String);

    impl ::std::ops::Deref for WaitingroomPreviewUrl {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomPreviewUrl> for ::std::string::String {
        fn from(value: WaitingroomPreviewUrl) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for WaitingroomPreviewUrl {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomPreviewUrl {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for WaitingroomPreviewUrl {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomQueryEvent {
            custom_page_html: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventCustomPageHtml>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDescription>,
                ::std::string::String,
            >,
            disable_session_renewal: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventDisableSessionRenewal>,
                ::std::string::String,
            >,
            event_end_time:
                ::std::result::Result<super::WaitingroomEventEndTime, ::std::string::String>,
            event_start_time:
                ::std::result::Result<super::WaitingroomEventStartTime, ::std::string::String>,
            name: ::std::result::Result<super::WaitingroomEventName, ::std::string::String>,
            new_users_per_minute: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventNewUsersPerMinute>,
                ::std::string::String,
            >,
            prequeue_start_time: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventPrequeueStartTime>,
                ::std::string::String,
            >,
            queueing_method: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventQueueingMethod>,
                ::std::string::String,
            >,
            session_duration: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventSessionDuration>,
                ::std::string::String,
            >,
            shuffle_at_event_start: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventShuffleAtEventStart>,
                ::std::string::String,
            >,
            suspended: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventSuspended>,
                ::std::string::String,
            >,
            total_active_users: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventTotalActiveUsers>,
                ::std::string::String,
            >,
            turnstile_action: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventTurnstileAction>,
                ::std::string::String,
            >,
            turnstile_mode: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEventTurnstileMode>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomQueryEvent {
            fn default() -> Self {
                Self {
                    custom_page_html: Ok(Default::default()),
                    description: Ok(Default::default()),
                    disable_session_renewal: Ok(Default::default()),
                    event_end_time: Err("no value supplied for event_end_time".to_string()),
                    event_start_time: Err("no value supplied for event_start_time".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    new_users_per_minute: Ok(Default::default()),
                    prequeue_start_time: Ok(Default::default()),
                    queueing_method: Ok(Default::default()),
                    session_duration: Ok(Default::default()),
                    shuffle_at_event_start: Ok(Default::default()),
                    suspended: Ok(Default::default()),
                    total_active_users: Ok(Default::default()),
                    turnstile_action: Ok(Default::default()),
                    turnstile_mode: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomQueryEvent {
            pub fn custom_page_html<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventCustomPageHtml>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_page_html = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_page_html: {e}")
                });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventDescription>,
                >,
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
                    ::std::option::Option<super::WaitingroomEventDisableSessionRenewal>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.disable_session_renewal = value.try_into().map_err(|e| {
                    format!("error converting supplied value for disable_session_renewal: {e}")
                });
                self
            }
            pub fn event_end_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomEventEndTime>,
                T::Error: ::std::fmt::Display,
            {
                self.event_end_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for event_end_time: {e}")
                });
                self
            }
            pub fn event_start_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomEventStartTime>,
                T::Error: ::std::fmt::Display,
            {
                self.event_start_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for event_start_time: {e}")
                });
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomEventName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn new_users_per_minute<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventNewUsersPerMinute>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.new_users_per_minute = value.try_into().map_err(|e| {
                    format!("error converting supplied value for new_users_per_minute: {e}")
                });
                self
            }
            pub fn prequeue_start_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventPrequeueStartTime>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.prequeue_start_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for prequeue_start_time: {e}")
                });
                self
            }
            pub fn queueing_method<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventQueueingMethod>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.queueing_method = value.try_into().map_err(|e| {
                    format!("error converting supplied value for queueing_method: {e}")
                });
                self
            }
            pub fn session_duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventSessionDuration>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.session_duration = value.try_into().map_err(|e| {
                    format!("error converting supplied value for session_duration: {e}")
                });
                self
            }
            pub fn shuffle_at_event_start<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventShuffleAtEventStart>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.shuffle_at_event_start = value.try_into().map_err(|e| {
                    format!("error converting supplied value for shuffle_at_event_start: {e}")
                });
                self
            }
            pub fn suspended<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomEventSuspended>>,
                T::Error: ::std::fmt::Display,
            {
                self.suspended = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for suspended: {e}"));
                self
            }
            pub fn total_active_users<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventTotalActiveUsers>,
                >,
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
                    ::std::option::Option<super::WaitingroomEventTurnstileAction>,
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
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEventTurnstileMode>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.turnstile_mode = value.try_into().map_err(|e| {
                    format!("error converting supplied value for turnstile_mode: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomQueryEvent> for super::WaitingroomQueryEvent {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomQueryEvent,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    custom_page_html: value.custom_page_html?,
                    description: value.description?,
                    disable_session_renewal: value.disable_session_renewal?,
                    event_end_time: value.event_end_time?,
                    event_start_time: value.event_start_time?,
                    name: value.name?,
                    new_users_per_minute: value.new_users_per_minute?,
                    prequeue_start_time: value.prequeue_start_time?,
                    queueing_method: value.queueing_method?,
                    session_duration: value.session_duration?,
                    shuffle_at_event_start: value.shuffle_at_event_start?,
                    suspended: value.suspended?,
                    total_active_users: value.total_active_users?,
                    turnstile_action: value.turnstile_action?,
                    turnstile_mode: value.turnstile_mode?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomQueryEvent> for WaitingroomQueryEvent {
            fn from(value: super::WaitingroomQueryEvent) -> Self {
                Self {
                    custom_page_html: Ok(value.custom_page_html),
                    description: Ok(value.description),
                    disable_session_renewal: Ok(value.disable_session_renewal),
                    event_end_time: Ok(value.event_end_time),
                    event_start_time: Ok(value.event_start_time),
                    name: Ok(value.name),
                    new_users_per_minute: Ok(value.new_users_per_minute),
                    prequeue_start_time: Ok(value.prequeue_start_time),
                    queueing_method: Ok(value.queueing_method),
                    session_duration: Ok(value.session_duration),
                    shuffle_at_event_start: Ok(value.shuffle_at_event_start),
                    suspended: Ok(value.suspended),
                    total_active_users: Ok(value.total_active_users),
                    turnstile_action: Ok(value.turnstile_action),
                    turnstile_mode: Ok(value.turnstile_mode),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomQueryPreview {
            custom_html:
                ::std::result::Result<super::WaitingroomCustomPageHtml, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomQueryPreview {
            fn default() -> Self {
                Self {
                    custom_html: Err("no value supplied for custom_html".to_string()),
                }
            }
        }

        impl WaitingroomQueryPreview {
            pub fn custom_html<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomCustomPageHtml>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_html = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for custom_html: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomQueryPreview> for super::WaitingroomQueryPreview {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomQueryPreview,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    custom_html: value.custom_html?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomQueryPreview> for WaitingroomQueryPreview {
            fn from(value: super::WaitingroomQueryPreview) -> Self {
                Self {
                    custom_html: Ok(value.custom_html),
                }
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

    ///If queue_all is `true`, all the traffic that is coming to a route will
    /// be sent to the waiting room. No new traffic can get to the route once
    /// this field is set and estimated time will become unavailable.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If queue_all is `true`, all the traffic that is coming
    /// to a route will be sent to the waiting room. No new traffic can get to
    /// the route once this field is set and estimated time will become
    /// unavailable.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomQueueAll(pub bool);

    impl ::std::ops::Deref for WaitingroomQueueAll {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomQueueAll> for bool {
        fn from(value: WaitingroomQueueAll) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for WaitingroomQueueAll {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomQueueAll {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomQueueAll {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomQueueAll {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomQueueAll {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///HTTP status code returned to a user while in the queue.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "HTTP status code returned to a user while in the
    /// queue.",
    ///  "examples": [
    ///    202
    ///  ],
    ///  "type": "integer",
    ///  "enum": [
    ///    200,
    ///    202,
    ///    429
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomQueueingStatusCode(i64);

    impl ::std::ops::Deref for WaitingroomQueueingStatusCode {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomQueueingStatusCode> for i64 {
        fn from(value: WaitingroomQueueingStatusCode) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<i64> for WaitingroomQueueingStatusCode {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(value: i64) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            if ![200_i64, 202_i64, 429_i64].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WaitingroomQueueingStatusCode {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomResponseCollection {
            errors: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::WaitingroomWaitingroom>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::WaitingroomResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::WaitingroomWaitingroom>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomResponseCollectionResultInfo>,
                >,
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

        impl ::std::convert::TryFrom<WaitingroomResponseCollection>
            for super::WaitingroomResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomResponseCollection,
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

        impl ::std::convert::From<super::WaitingroomResponseCollection> for WaitingroomResponseCollection {
            fn from(value: super::WaitingroomResponseCollection) -> Self {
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
        pub struct WaitingroomResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<WaitingroomResponseCollectionResultInfo>
            for super::WaitingroomResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomResponseCollectionResultInfo>
            for WaitingroomResponseCollectionResultInfo
        {
            fn from(value: super::WaitingroomResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum WaitingroomRuleAction {
        #[serde(rename = "bypass_waiting_room")]
        BypassWaitingRoom,
    }

    impl ::std::fmt::Display for WaitingroomRuleAction {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::BypassWaitingRoom => f.write_str("bypass_waiting_room"),
            }
        }
    }

    impl ::std::str::FromStr for WaitingroomRuleAction {
        type Err = crate::waiting::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            match value {
                "bypass_waiting_room" => Ok(Self::BypassWaitingRoom),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomRuleAction {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WaitingroomRuleAction {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WaitingroomRuleAction {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    ///When set to true, the rule is enabled.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When set to true, the rule is enabled.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomRuleEnabled(pub bool);

    impl ::std::ops::Deref for WaitingroomRuleEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomRuleEnabled> for bool {
        fn from(value: WaitingroomRuleEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for WaitingroomRuleEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomRuleEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomRuleEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomRuleEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomRuleEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Reorder the position of a rule
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Reorder the position of a rule",
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "index": {
    ///          "description": "Places the rule in the exact position specified
    /// by the integer number <POSITION_NUMBER>. Position numbers start with 1.
    /// Existing rules in the ruleset from the specified position number onward
    /// are shifted one position (no rule is overwritten).",
    ///          "type": "integer",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "before": {
    ///          "description": "Places the rule before rule <RULE_ID>. Use this
    /// argument with an empty rule ID value (\"\") to set the rule as the first
    /// rule in the ruleset.",
    ///          "examples": [
    ///            "<RULE_ID>"
    ///          ],
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "after": {
    ///          "description": "Places the rule after rule <RULE_ID>. Use this
    /// argument with an empty rule ID value (\"\") to set the rule as the last
    /// rule in the ruleset.",
    ///          "examples": [
    ///            "<RULE_ID>"
    ///          ],
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum WaitingroomRulePosition {
        Variant0 {
            ///Places the rule in the exact position specified by the integer
            /// number <POSITION_NUMBER>. Position numbers start with 1.
            /// Existing rules in the ruleset from the specified position number
            /// onward are shifted one position (no rule is overwritten).
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            index: ::std::option::Option<i64>,
        },
        Variant1 {
            ///Places the rule before rule <RULE_ID>. Use this argument with an
            /// empty rule ID value ("") to set the rule as the first rule in
            /// the ruleset.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            before: ::std::option::Option<::std::string::String>,
        },
        Variant2 {
            ///Places the rule after rule <RULE_ID>. Use this argument with an
            /// empty rule ID value ("") to set the rule as the last rule in the
            /// ruleset.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            after: ::std::option::Option<::std::string::String>,
        },
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomRuleResult {
            action: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRuleAction>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRuleDescription>,
                ::std::string::String,
            >,
            enabled: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRuleEnabled>,
                ::std::string::String,
            >,
            expression: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRuleExpression>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRuleId>,
                ::std::string::String,
            >,
            last_updated: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTimestamp>,
                ::std::string::String,
            >,
            version: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRuleVersion>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomRuleResult {
            fn default() -> Self {
                Self {
                    action: Ok(Default::default()),
                    description: Ok(Default::default()),
                    enabled: Ok(Default::default()),
                    expression: Ok(Default::default()),
                    id: Ok(Default::default()),
                    last_updated: Ok(Default::default()),
                    version: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomRuleResult {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomRuleAction>>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomRuleDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomRuleEnabled>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn expression<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomRuleExpression>>,
                T::Error: ::std::fmt::Display,
            {
                self.expression = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expression: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomRuleId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn last_updated<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.last_updated = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for last_updated: {e}"));
                self
            }
            pub fn version<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomRuleVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.version = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for version: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomRuleResult> for super::WaitingroomRuleResult {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomRuleResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                    description: value.description?,
                    enabled: value.enabled?,
                    expression: value.expression?,
                    id: value.id?,
                    last_updated: value.last_updated?,
                    version: value.version?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomRuleResult> for WaitingroomRuleResult {
            fn from(value: super::WaitingroomRuleResult) -> Self {
                Self {
                    action: Ok(value.action),
                    description: Ok(value.description),
                    enabled: Ok(value.enabled),
                    expression: Ok(value.expression),
                    id: Ok(value.id),
                    last_updated: Ok(value.last_updated),
                    version: Ok(value.version),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomRuleVersion(pub ::std::string::String);

    impl ::std::ops::Deref for WaitingroomRuleVersion {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomRuleVersion> for ::std::string::String {
        fn from(value: WaitingroomRuleVersion) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for WaitingroomRuleVersion {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomRuleVersion {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for WaitingroomRuleVersion {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomRulesResponseCollection {
            errors: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::WaitingroomRuleResult>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::WaitingroomRulesResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomRulesResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomRulesResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::WaitingroomRuleResult>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomRulesResponseCollectionResultInfo>,
                >,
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

        impl ::std::convert::TryFrom<WaitingroomRulesResponseCollection>
            for super::WaitingroomRulesResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomRulesResponseCollection,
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

        impl ::std::convert::From<super::WaitingroomRulesResponseCollection>
            for WaitingroomRulesResponseCollection
        {
            fn from(value: super::WaitingroomRulesResponseCollection) -> Self {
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
        pub struct WaitingroomRulesResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomRulesResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomRulesResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<WaitingroomRulesResponseCollectionResultInfo>
            for super::WaitingroomRulesResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomRulesResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomRulesResponseCollectionResultInfo>
            for WaitingroomRulesResponseCollectionResultInfo
        {
            fn from(value: super::WaitingroomRulesResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomSchemasApiResponseCommon {
            errors: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            messages: ::std::result::Result<super::WaitingroomMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomSchemasApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomSchemasApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomMessages>,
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

        impl ::std::convert::TryFrom<WaitingroomSchemasApiResponseCommon>
            for super::WaitingroomSchemasApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomSchemasApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomSchemasApiResponseCommon>
            for WaitingroomSchemasApiResponseCommon
        {
            fn from(value: super::WaitingroomSchemasApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

    ///Whether to allow verified search engine crawlers to bypass all waiting
    /// rooms on this zone. Verified search engine crawlers will not be
    /// tracked or counted by the waiting room system, and will not appear
    /// in waiting room analytics.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether to allow verified search engine crawlers to
    /// bypass all waiting rooms on this zone.\nVerified search engine crawlers
    /// will not be tracked or counted by the waiting room system,\nand will not
    /// appear in waiting room analytics.\n",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomSearchEngineCrawlerBypass(pub bool);

    impl ::std::ops::Deref for WaitingroomSearchEngineCrawlerBypass {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomSearchEngineCrawlerBypass> for bool {
        fn from(value: WaitingroomSearchEngineCrawlerBypass) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for WaitingroomSearchEngineCrawlerBypass {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomSearchEngineCrawlerBypass {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomSearchEngineCrawlerBypass {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomSearchEngineCrawlerBypass {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomSearchEngineCrawlerBypass {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Lifetime of a cookie (in minutes) set by Cloudflare for users who get
    /// access to the route. If a user is not seen by Cloudflare again in that
    /// time period, they will be treated as a new user that visits the route.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Lifetime of a cookie (in minutes) set by Cloudflare for
    /// users who get access to the route. If a user is not seen by Cloudflare
    /// again in that time period, they will be treated as a new user that
    /// visits the route.",
    ///  "type": "integer",
    ///  "maximum": 30.0,
    ///  "minimum": 1.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomSessionDuration(pub ::std::num::NonZeroU64);

    impl ::std::ops::Deref for WaitingroomSessionDuration {
        type Target = ::std::num::NonZeroU64;
        fn deref(&self) -> &::std::num::NonZeroU64 {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomSessionDuration> for ::std::num::NonZeroU64 {
        fn from(value: WaitingroomSessionDuration) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::num::NonZeroU64> for WaitingroomSessionDuration {
        fn from(value: ::std::num::NonZeroU64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomSessionDuration {
        type Err = <::std::num::NonZeroU64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomSessionDuration {
        type Error = <::std::num::NonZeroU64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomSessionDuration {
        type Error = <::std::num::NonZeroU64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomSessionDuration {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomSingleResponse {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result: ::std::result::Result<super::WaitingroomWaitingroom, ::std::string::String>,
            success: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomSingleResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomSingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomWaitingroom>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomSingleResponse> for super::WaitingroomSingleResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomSingleResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomSingleResponse> for WaitingroomSingleResponse {
            fn from(value: super::WaitingroomSingleResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum WaitingroomStatus {
        #[serde(rename = "event_prequeueing")]
        EventPrequeueing,
        #[serde(rename = "not_queueing")]
        NotQueueing,
        #[serde(rename = "queueing")]
        Queueing,
        #[serde(rename = "suspended")]
        Suspended,
    }

    impl ::std::fmt::Display for WaitingroomStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::EventPrequeueing => f.write_str("event_prequeueing"),
                Self::NotQueueing => f.write_str("not_queueing"),
                Self::Queueing => f.write_str("queueing"),
                Self::Suspended => f.write_str("suspended"),
            }
        }
    }

    impl ::std::str::FromStr for WaitingroomStatus {
        type Err = crate::waiting::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            match value {
                "event_prequeueing" => Ok(Self::EventPrequeueing),
                "not_queueing" => Ok(Self::NotQueueing),
                "queueing" => Ok(Self::Queueing),
                "suspended" => Ok(Self::Suspended),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomStatus {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WaitingroomStatus {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WaitingroomStatus {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomStatusResponse {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result: ::std::result::Result<
                super::WaitingroomStatusResponseResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomStatusResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomStatusResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomStatusResponseResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomStatusResponse> for super::WaitingroomStatusResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomStatusResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomStatusResponse> for WaitingroomStatusResponse {
            fn from(value: super::WaitingroomStatusResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomStatusResponseResult {
            estimated_queued_users: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEstimatedQueuedUsers>,
                ::std::string::String,
            >,
            estimated_total_active_users: ::std::result::Result<
                ::std::option::Option<super::WaitingroomEstimatedTotalActiveUsers>,
                ::std::string::String,
            >,
            event_id: ::std::result::Result<
                ::std::option::Option<super::WaitingroomStatusEventId>,
                ::std::string::String,
            >,
            max_estimated_time_minutes: ::std::result::Result<
                ::std::option::Option<super::WaitingroomMaxEstimatedTimeMinutes>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::WaitingroomStatus>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomStatusResponseResult {
            fn default() -> Self {
                Self {
                    estimated_queued_users: Ok(Default::default()),
                    estimated_total_active_users: Ok(Default::default()),
                    event_id: Ok(Default::default()),
                    max_estimated_time_minutes: Ok(Default::default()),
                    status: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomStatusResponseResult {
            pub fn estimated_queued_users<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEstimatedQueuedUsers>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.estimated_queued_users = value.try_into().map_err(|e| {
                    format!("error converting supplied value for estimated_queued_users: {e}")
                });
                self
            }
            pub fn estimated_total_active_users<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomEstimatedTotalActiveUsers>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.estimated_total_active_users = value.try_into().map_err(|e| {
                    format!("error converting supplied value for estimated_total_active_users: {e}")
                });
                self
            }
            pub fn event_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomStatusEventId>>,
                T::Error: ::std::fmt::Display,
            {
                self.event_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for event_id: {e}"));
                self
            }
            pub fn max_estimated_time_minutes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomMaxEstimatedTimeMinutes>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.max_estimated_time_minutes = value.try_into().map_err(|e| {
                    format!("error converting supplied value for max_estimated_time_minutes: {e}")
                });
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomStatus>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomStatusResponseResult>
            for super::WaitingroomStatusResponseResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomStatusResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    estimated_queued_users: value.estimated_queued_users?,
                    estimated_total_active_users: value.estimated_total_active_users?,
                    event_id: value.event_id?,
                    max_estimated_time_minutes: value.max_estimated_time_minutes?,
                    status: value.status?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomStatusResponseResult>
            for WaitingroomStatusResponseResult
        {
            fn from(value: super::WaitingroomStatusResponseResult) -> Self {
                Self {
                    estimated_queued_users: Ok(value.estimated_queued_users),
                    estimated_total_active_users: Ok(value.estimated_total_active_users),
                    event_id: Ok(value.event_id),
                    max_estimated_time_minutes: Ok(value.max_estimated_time_minutes),
                    status: Ok(value.status),
                }
            }
        }

    ///Suspends or allows traffic going to the waiting room. If set to `true`,
    /// the traffic will not go to the waiting room.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Suspends or allows traffic going to the waiting room.
    /// If set to `true`, the traffic will not go to the waiting room.",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomSuspended(pub bool);

    impl ::std::ops::Deref for WaitingroomSuspended {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomSuspended> for bool {
        fn from(value: WaitingroomSuspended) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for WaitingroomSuspended {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomSuspended {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomSuspended {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomSuspended {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomSuspended {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`WaitingroomTimestamp`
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
    pub struct WaitingroomTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for WaitingroomTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomTimestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: WaitingroomTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for WaitingroomTimestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Sets the total number of active user sessions on the route at a point in
    /// time. A route is a combination of host and path on which a waiting room
    /// is available. This value is used as a baseline for the total number of
    /// active user sessions on the route. It is possible to have a situation
    /// where there are more or less active users sessions on the route based on
    /// the traffic patterns at that time around the world.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Sets the total number of active user sessions on the route at a point in time. A route is a combination of host and path on which a waiting room is available. This value is used as a baseline for the total number of active user sessions on the route. It is possible to have a situation where there are more or less active users sessions on the route based on the traffic patterns at that time around the world.",
    ///  "type": "integer",
    ///  "maximum": 2147483647.0,
    ///  "minimum": 200.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomTotalActiveUsers(pub i64);

    impl ::std::ops::Deref for WaitingroomTotalActiveUsers {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomTotalActiveUsers> for i64 {
        fn from(value: WaitingroomTotalActiveUsers) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for WaitingroomTotalActiveUsers {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for WaitingroomTotalActiveUsers {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomTotalActiveUsers {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for WaitingroomTotalActiveUsers {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for WaitingroomTotalActiveUsers {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`WaitingroomUpdateRules`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/waitingroom_create_rule"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct WaitingroomUpdateRules(pub ::std::vec::Vec<WaitingroomCreateRule>);

    impl ::std::ops::Deref for WaitingroomUpdateRules {
        type Target = ::std::vec::Vec<WaitingroomCreateRule>;
        fn deref(&self) -> &::std::vec::Vec<WaitingroomCreateRule> {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomUpdateRules> for ::std::vec::Vec<WaitingroomCreateRule> {
        fn from(value: WaitingroomUpdateRules) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<WaitingroomCreateRule>> for WaitingroomUpdateRules {
        fn from(value: ::std::vec::Vec<WaitingroomCreateRule>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomWaitingRoomIdResponse {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result: ::std::result::Result<
                super::WaitingroomWaitingRoomIdResponseResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomWaitingRoomIdResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomWaitingRoomIdResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomWaitingRoomIdResponseResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomWaitingRoomIdResponse>
            for super::WaitingroomWaitingRoomIdResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomWaitingRoomIdResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomWaitingRoomIdResponse>
            for WaitingroomWaitingRoomIdResponse
        {
            fn from(value: super::WaitingroomWaitingRoomIdResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomWaitingRoomIdResponseResult {
            id: ::std::result::Result<
                ::std::option::Option<super::WaitingroomWaitingRoomId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomWaitingRoomIdResponseResult {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomWaitingRoomIdResponseResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomWaitingRoomId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomWaitingRoomIdResponseResult>
            for super::WaitingroomWaitingRoomIdResponseResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomWaitingRoomIdResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::WaitingroomWaitingRoomIdResponseResult>
            for WaitingroomWaitingRoomIdResponseResult
        {
            fn from(value: super::WaitingroomWaitingRoomIdResponseResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomWaitingroom {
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
            created_on: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTimestamp>,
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
            host: ::std::result::Result<
                ::std::option::Option<super::WaitingroomHost>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::WaitingroomWaitingRoomId>,
                ::std::string::String,
            >,
            json_response_enabled: ::std::result::Result<
                ::std::option::Option<super::WaitingroomJsonResponseEnabled>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTimestamp>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::WaitingroomName>,
                ::std::string::String,
            >,
            new_users_per_minute: ::std::result::Result<
                ::std::option::Option<super::WaitingroomNewUsersPerMinute>,
                ::std::string::String,
            >,
            next_event_prequeue_start_time: ::std::result::Result<
                ::std::option::Option<super::WaitingroomNextEventPrequeueStartTime>,
                ::std::string::String,
            >,
            next_event_start_time: ::std::result::Result<
                ::std::option::Option<super::WaitingroomNextEventStartTime>,
                ::std::string::String,
            >,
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
            total_active_users: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTotalActiveUsers>,
                ::std::string::String,
            >,
            turnstile_action: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTurnstileAction>,
                ::std::string::String,
            >,
            turnstile_mode: ::std::result::Result<
                ::std::option::Option<super::WaitingroomTurnstileMode>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomWaitingroom {
            fn default() -> Self {
                Self {
                    additional_routes: Ok(Default::default()),
                    cookie_attributes: Ok(Default::default()),
                    cookie_suffix: Ok(Default::default()),
                    created_on: Ok(Default::default()),
                    custom_page_html: Ok(Default::default()),
                    default_template_language: Ok(Default::default()),
                    description: Ok(Default::default()),
                    disable_session_renewal: Ok(Default::default()),
                    enabled_origin_commands: Ok(Default::default()),
                    host: Ok(Default::default()),
                    id: Ok(Default::default()),
                    json_response_enabled: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    name: Ok(Default::default()),
                    new_users_per_minute: Ok(Default::default()),
                    next_event_prequeue_start_time: Ok(Default::default()),
                    next_event_start_time: Ok(Default::default()),
                    path: Ok(Default::default()),
                    queue_all: Ok(Default::default()),
                    queueing_method: Ok(Default::default()),
                    queueing_status_code: Ok(Default::default()),
                    session_duration: Ok(Default::default()),
                    suspended: Ok(Default::default()),
                    total_active_users: Ok(Default::default()),
                    turnstile_action: Ok(Default::default()),
                    turnstile_mode: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomWaitingroom {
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
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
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
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomHost>>,
                T::Error: ::std::fmt::Display,
            {
                self.host = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for host: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomWaitingRoomId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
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
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomTimestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::WaitingroomName>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn new_users_per_minute<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomNewUsersPerMinute>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.new_users_per_minute = value.try_into().map_err(|e| {
                    format!("error converting supplied value for new_users_per_minute: {e}")
                });
                self
            }
            pub fn next_event_prequeue_start_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomNextEventPrequeueStartTime>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.next_event_prequeue_start_time = value.try_into().map_err(|e| {
                    format!(
                        "error converting supplied value for next_event_prequeue_start_time: {e}"
                    )
                });
                self
            }
            pub fn next_event_start_time<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomNextEventStartTime>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.next_event_start_time = value.try_into().map_err(|e| {
                    format!("error converting supplied value for next_event_start_time: {e}")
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
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomTotalActiveUsers>,
                >,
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

        impl ::std::convert::TryFrom<WaitingroomWaitingroom> for super::WaitingroomWaitingroom {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomWaitingroom,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    additional_routes: value.additional_routes?,
                    cookie_attributes: value.cookie_attributes?,
                    cookie_suffix: value.cookie_suffix?,
                    created_on: value.created_on?,
                    custom_page_html: value.custom_page_html?,
                    default_template_language: value.default_template_language?,
                    description: value.description?,
                    disable_session_renewal: value.disable_session_renewal?,
                    enabled_origin_commands: value.enabled_origin_commands?,
                    host: value.host?,
                    id: value.id?,
                    json_response_enabled: value.json_response_enabled?,
                    modified_on: value.modified_on?,
                    name: value.name?,
                    new_users_per_minute: value.new_users_per_minute?,
                    next_event_prequeue_start_time: value.next_event_prequeue_start_time?,
                    next_event_start_time: value.next_event_start_time?,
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

        impl ::std::convert::From<super::WaitingroomWaitingroom> for WaitingroomWaitingroom {
            fn from(value: super::WaitingroomWaitingroom) -> Self {
                Self {
                    additional_routes: Ok(value.additional_routes),
                    cookie_attributes: Ok(value.cookie_attributes),
                    cookie_suffix: Ok(value.cookie_suffix),
                    created_on: Ok(value.created_on),
                    custom_page_html: Ok(value.custom_page_html),
                    default_template_language: Ok(value.default_template_language),
                    description: Ok(value.description),
                    disable_session_renewal: Ok(value.disable_session_renewal),
                    enabled_origin_commands: Ok(value.enabled_origin_commands),
                    host: Ok(value.host),
                    id: Ok(value.id),
                    json_response_enabled: Ok(value.json_response_enabled),
                    modified_on: Ok(value.modified_on),
                    name: Ok(value.name),
                    new_users_per_minute: Ok(value.new_users_per_minute),
                    next_event_prequeue_start_time: Ok(value.next_event_prequeue_start_time),
                    next_event_start_time: Ok(value.next_event_start_time),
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

        #[derive(Clone, Debug)]
        pub struct WaitingroomZoneSettingsResponse {
            errors: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            messages: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            result: ::std::result::Result<
                super::WaitingroomZoneSettingsResponseResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for WaitingroomZoneSettingsResponse {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl WaitingroomZoneSettingsResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomZoneSettingsResponseResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomZoneSettingsResponse>
            for super::WaitingroomZoneSettingsResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomZoneSettingsResponse,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomZoneSettingsResponse>
            for WaitingroomZoneSettingsResponse
        {
            fn from(value: super::WaitingroomZoneSettingsResponse) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct WaitingroomZoneSettingsResponseResult {
            search_engine_crawler_bypass: ::std::result::Result<
                super::WaitingroomSearchEngineCrawlerBypass,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomZoneSettingsResponseResult {
            fn default() -> Self {
                Self {
                    search_engine_crawler_bypass: Err(
                        "no value supplied for search_engine_crawler_bypass".to_string(),
                    ),
                }
            }
        }

        impl WaitingroomZoneSettingsResponseResult {
            pub fn search_engine_crawler_bypass<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::WaitingroomSearchEngineCrawlerBypass>,
                T::Error: ::std::fmt::Display,
            {
                self.search_engine_crawler_bypass = value.try_into().map_err(|e| {
                    format!("error converting supplied value for search_engine_crawler_bypass: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomZoneSettingsResponseResult>
            for super::WaitingroomZoneSettingsResponseResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomZoneSettingsResponseResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    search_engine_crawler_bypass: value.search_engine_crawler_bypass?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomZoneSettingsResponseResult>
            for WaitingroomZoneSettingsResponseResult
        {
            fn from(value: super::WaitingroomZoneSettingsResponseResult) -> Self {
                Self {
                    search_engine_crawler_bypass: Ok(value.search_engine_crawler_bypass),
                }
            }
        }
