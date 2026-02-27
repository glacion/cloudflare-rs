use crate::web::types::*;

    #[serde(deny_unknown_fields)]
    pub enum Web3ApiResponseCollection {}

        #[derive(Clone, Debug)]
        pub struct Web3ApiResponseCommon {
            errors: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            messages: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            result:
                ::std::result::Result<super::Web3ApiResponseCommonResult, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl Web3ApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3ApiResponseCommonResult>,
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

        impl ::std::convert::TryFrom<Web3ApiResponseCommon> for super::Web3ApiResponseCommon {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ApiResponseCommon> for Web3ApiResponseCommon {
            fn from(value: super::Web3ApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct Web3ApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::Web3ApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl Web3ApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::Web3ApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::Web3Messages>,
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

        impl ::std::convert::TryFrom<Web3ApiResponseCommonFailure> for super::Web3ApiResponseCommonFailure {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ApiResponseCommonFailure> for Web3ApiResponseCommonFailure {
            fn from(value: super::Web3ApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct Web3ApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl Web3ApiResponseCommonFailureErrorsItem {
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

        impl ::std::convert::TryFrom<Web3ApiResponseCommonFailureErrorsItem>
            for super::Web3ApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ApiResponseCommonFailureErrorsItem>
            for Web3ApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::Web3ApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///Provides the API response.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Provides the API response.",
    ///  "type": "object",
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
    pub enum Web3ApiResponseCommonResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Value>),
        String(::std::string::String),
    }

    impl ::std::convert::From<::std::vec::Vec<::serde_json::Value>> for Web3ApiResponseCommonResult {
        fn from(value: ::std::vec::Vec<::serde_json::Value>) -> Self {
            Self::Array(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct Web3ApiResponseSingle {
            errors: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            messages: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            result:
                ::std::result::Result<super::Web3ApiResponseSingleResult, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::Web3ApiResponseSingleResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ApiResponseSingle {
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

        impl Web3ApiResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3ApiResponseSingleResult>,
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
                    ::std::option::Option<super::Web3ApiResponseSingleResultInfo>,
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

        impl ::std::convert::TryFrom<Web3ApiResponseSingle> for super::Web3ApiResponseSingle {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ApiResponseSingle,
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

        impl ::std::convert::From<super::Web3ApiResponseSingle> for Web3ApiResponseSingle {
            fn from(value: super::Web3ApiResponseSingle) -> Self {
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
        pub struct Web3ApiResponseSingleId {
            errors: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            messages: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            result:
                ::std::result::Result<super::Web3ApiResponseSingleIdResult, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ApiResponseSingleId {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl Web3ApiResponseSingleId {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3ApiResponseSingleIdResult>,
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

        impl ::std::convert::TryFrom<Web3ApiResponseSingleId> for super::Web3ApiResponseSingleId {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ApiResponseSingleId,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ApiResponseSingleId> for Web3ApiResponseSingleId {
            fn from(value: super::Web3ApiResponseSingleId) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct Web3ApiResponseSingleIdResult {
            id: ::std::result::Result<super::Web3Identifier, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ApiResponseSingleIdResult {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl Web3ApiResponseSingleIdResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Identifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3ApiResponseSingleIdResult>
            for super::Web3ApiResponseSingleIdResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ApiResponseSingleIdResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::Web3ApiResponseSingleIdResult> for Web3ApiResponseSingleIdResult {
            fn from(value: super::Web3ApiResponseSingleIdResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

    ///Provides the API response.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Provides the API response.",
    ///  "type": "object",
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
    pub enum Web3ApiResponseSingleResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Value>),
        String(::std::string::String),
    }

    impl ::std::convert::From<::std::vec::Vec<::serde_json::Value>> for Web3ApiResponseSingleResult {
        fn from(value: ::std::vec::Vec<::serde_json::Value>) -> Self {
            Self::Array(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct Web3ApiResponseSingleResultInfo {
            subtype_0: ::std::result::Result<
                ::std::option::Option<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
            subtype_1: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for Web3ApiResponseSingleResultInfo {
            fn default() -> Self {
                Self {
                    subtype_0: Ok(Default::default()),
                    subtype_1: Ok(Default::default()),
                }
            }
        }

        impl Web3ApiResponseSingleResultInfo {
            pub fn subtype_0<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_0 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_0: {e}"));
                self
            }
            pub fn subtype_1<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_1 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_1: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3ApiResponseSingleResultInfo>
            for super::Web3ApiResponseSingleResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ApiResponseSingleResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    subtype_0: value.subtype_0?,
                    subtype_1: value.subtype_1?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ApiResponseSingleResultInfo>
            for Web3ApiResponseSingleResultInfo
        {
            fn from(value: super::Web3ApiResponseSingleResultInfo) -> Self {
                Self {
                    subtype_0: Ok(value.subtype_0),
                    subtype_1: Ok(value.subtype_1),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub enum Web3CollectionResponse {}

        #[derive(Clone, Debug)]
        pub struct Web3ContentListDetails {
            action: ::std::result::Result<
                ::std::option::Option<super::Web3ContentListAction>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for Web3ContentListDetails {
            fn default() -> Self {
                Self {
                    action: Ok(Default::default()),
                }
            }
        }

        impl Web3ContentListDetails {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3ContentListAction>>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3ContentListDetails> for super::Web3ContentListDetails {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ContentListDetails,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ContentListDetails> for Web3ContentListDetails {
            fn from(value: super::Web3ContentListDetails) -> Self {
                Self {
                    action: Ok(value.action),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct Web3ContentListDetailsResponse {
            errors: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            messages: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            result: ::std::result::Result<super::Web3ContentListDetails, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::Web3ContentListDetailsResponseResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ContentListDetailsResponse {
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

        impl Web3ContentListDetailsResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3ContentListDetails>,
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
                    ::std::option::Option<super::Web3ContentListDetailsResponseResultInfo>,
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

        impl ::std::convert::TryFrom<Web3ContentListDetailsResponse>
            for super::Web3ContentListDetailsResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ContentListDetailsResponse,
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

        impl ::std::convert::From<super::Web3ContentListDetailsResponse>
            for Web3ContentListDetailsResponse
        {
            fn from(value: super::Web3ContentListDetailsResponse) -> Self {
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
        pub struct Web3ContentListDetailsResponseResultInfo {
            subtype_0: ::std::result::Result<
                ::std::option::Option<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
            subtype_1: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for Web3ContentListDetailsResponseResultInfo {
            fn default() -> Self {
                Self {
                    subtype_0: Ok(Default::default()),
                    subtype_1: Ok(Default::default()),
                }
            }
        }

        impl Web3ContentListDetailsResponseResultInfo {
            pub fn subtype_0<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_0 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_0: {e}"));
                self
            }
            pub fn subtype_1<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_1 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_1: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3ContentListDetailsResponseResultInfo>
            for super::Web3ContentListDetailsResponseResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ContentListDetailsResponseResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    subtype_0: value.subtype_0?,
                    subtype_1: value.subtype_1?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ContentListDetailsResponseResultInfo>
            for Web3ContentListDetailsResponseResultInfo
        {
            fn from(value: super::Web3ContentListDetailsResponseResultInfo) -> Self {
                Self {
                    subtype_0: Ok(value.subtype_0),
                    subtype_1: Ok(value.subtype_1),
                }
            }
        }

    ///Provides content list entries.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Provides content list entries.",
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/web3_content_list_entry"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct Web3ContentListEntries(pub ::std::vec::Vec<Web3ContentListEntry>);

    impl ::std::ops::Deref for Web3ContentListEntries {
        type Target = ::std::vec::Vec<Web3ContentListEntry>;
        fn deref(&self) -> &::std::vec::Vec<Web3ContentListEntry> {
            &self.0
        }
    }

    impl ::std::convert::From<Web3ContentListEntries> for ::std::vec::Vec<Web3ContentListEntry> {
        fn from(value: Web3ContentListEntries) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<Web3ContentListEntry>> for Web3ContentListEntries {
        fn from(value: ::std::vec::Vec<Web3ContentListEntry>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct Web3ContentListEntry {
            content: ::std::result::Result<
                ::std::option::Option<super::Web3ContentListEntryContent>,
                ::std::string::String,
            >,
            created_on: ::std::result::Result<
                ::std::option::Option<super::Web3Timestamp>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::Web3ContentListEntryDescription>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::Web3Identifier>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<super::Web3Timestamp>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::Web3ContentListEntryType>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for Web3ContentListEntry {
            fn default() -> Self {
                Self {
                    content: Ok(Default::default()),
                    created_on: Ok(Default::default()),
                    description: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    type_: Ok(Default::default()),
                }
            }
        }

        impl Web3ContentListEntry {
            pub fn content<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::Web3ContentListEntryContent>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.content = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for content: {e}"));
                self
            }
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Timestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::Web3ContentListEntryDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Identifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Timestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3ContentListEntryType>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3ContentListEntry> for super::Web3ContentListEntry {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ContentListEntry,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    content: value.content?,
                    created_on: value.created_on?,
                    description: value.description?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ContentListEntry> for Web3ContentListEntry {
            fn from(value: super::Web3ContentListEntry) -> Self {
                Self {
                    content: Ok(value.content),
                    created_on: Ok(value.created_on),
                    description: Ok(value.description),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub enum Web3ContentListEntryCollectionResponse {}

    ///Specify the CID or content path of content to block.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the CID or content path of content to block.",
    ///  "examples": [
    ///    "QmPZ9gcCEpqKTo6aq61g2nXGUhM4iCL3ewB6LDXZCtioEB"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 500
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    ///Specify the CID or content path of content to block.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the CID or content path of content to block.",
    ///  "examples": [
    ///    "QmPZ9gcCEpqKTo6aq61g2nXGUhM4iCL3ewB6LDXZCtioEB"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 500
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct Web3ContentListEntryContent(::std::string::String);

    impl ::std::ops::Deref for Web3ContentListEntryContent {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<Web3ContentListEntryContent> for ::std::string::String {
        fn from(value: Web3ContentListEntryContent) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for Web3ContentListEntryContent {
        type Err = crate::web::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            if value.chars().count() > 500usize {
                return Err("longer than 500 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for Web3ContentListEntryContent {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Web3ContentListEntryContent {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Web3ContentListEntryContent {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for Web3ContentListEntryContent {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::web::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct Web3ContentListEntryCreateRequest {
            content:
                ::std::result::Result<super::Web3ContentListEntryContent, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::Web3ContentListEntryDescription>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<super::Web3ContentListEntryType, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ContentListEntryCreateRequest {
            fn default() -> Self {
                Self {
                    content: Err("no value supplied for content".to_string()),
                    description: Ok(Default::default()),
                    type_: Err("no value supplied for type_".to_string()),
                }
            }
        }

        impl Web3ContentListEntryCreateRequest {
            pub fn content<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3ContentListEntryContent>,
                T::Error: ::std::fmt::Display,
            {
                self.content = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for content: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::Web3ContentListEntryDescription>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3ContentListEntryType>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3ContentListEntryCreateRequest>
            for super::Web3ContentListEntryCreateRequest
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ContentListEntryCreateRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    content: value.content?,
                    description: value.description?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ContentListEntryCreateRequest>
            for Web3ContentListEntryCreateRequest
        {
            fn from(value: super::Web3ContentListEntryCreateRequest) -> Self {
                Self {
                    content: Ok(value.content),
                    description: Ok(value.description),
                    type_: Ok(value.type_),
                }
            }
        }

    ///Specify an optional description of the content list entry.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify an optional description of the content list
    /// entry.",
    ///  "examples": [
    ///    "this is my content list entry"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 500
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct Web3ContentListEntryDescription(::std::string::String);

    impl ::std::ops::Deref for Web3ContentListEntryDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<Web3ContentListEntryDescription> for ::std::string::String {
        fn from(value: Web3ContentListEntryDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for Web3ContentListEntryDescription {
        type Err = crate::web::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            if value.chars().count() > 500usize {
                return Err("longer than 500 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for Web3ContentListEntryDescription {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Web3ContentListEntryDescription {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Web3ContentListEntryDescription {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for Web3ContentListEntryDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::web::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct Web3ContentListEntrySingleResponse {
            errors: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            messages: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            result: ::std::result::Result<super::Web3ContentListEntry, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::Web3ContentListEntrySingleResponseResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ContentListEntrySingleResponse {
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

        impl Web3ContentListEntrySingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3ContentListEntry>,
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
                    ::std::option::Option<super::Web3ContentListEntrySingleResponseResultInfo>,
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

        impl ::std::convert::TryFrom<Web3ContentListEntrySingleResponse>
            for super::Web3ContentListEntrySingleResponse
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ContentListEntrySingleResponse,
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

        impl ::std::convert::From<super::Web3ContentListEntrySingleResponse>
            for Web3ContentListEntrySingleResponse
        {
            fn from(value: super::Web3ContentListEntrySingleResponse) -> Self {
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
        pub struct Web3ContentListEntrySingleResponseResultInfo {
            subtype_0: ::std::result::Result<
                ::std::option::Option<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
            subtype_1: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for Web3ContentListEntrySingleResponseResultInfo {
            fn default() -> Self {
                Self {
                    subtype_0: Ok(Default::default()),
                    subtype_1: Ok(Default::default()),
                }
            }
        }

        impl Web3ContentListEntrySingleResponseResultInfo {
            pub fn subtype_0<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_0 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_0: {e}"));
                self
            }
            pub fn subtype_1<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_1 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_1: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3ContentListEntrySingleResponseResultInfo>
            for super::Web3ContentListEntrySingleResponseResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ContentListEntrySingleResponseResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    subtype_0: value.subtype_0?,
                    subtype_1: value.subtype_1?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ContentListEntrySingleResponseResultInfo>
            for Web3ContentListEntrySingleResponseResultInfo
        {
            fn from(value: super::Web3ContentListEntrySingleResponseResultInfo) -> Self {
                Self {
                    subtype_0: Ok(value.subtype_0),
                    subtype_1: Ok(value.subtype_1),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum Web3ContentListEntryType {
        #[serde(rename = "cid")]
        Cid,
        #[serde(rename = "content_path")]
        ContentPath,
    }

    impl ::std::fmt::Display for Web3ContentListEntryType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Cid => f.write_str("cid"),
                Self::ContentPath => f.write_str("content_path"),
            }
        }
    }

    impl ::std::str::FromStr for Web3ContentListEntryType {
        type Err = crate::web::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            match value {
                "cid" => Ok(Self::Cid),
                "content_path" => Ok(Self::ContentPath),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for Web3ContentListEntryType {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Web3ContentListEntryType {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Web3ContentListEntryType {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct Web3ContentListUpdateRequest {
            action: ::std::result::Result<super::Web3ContentListAction, ::std::string::String>,
            entries: ::std::result::Result<super::Web3ContentListEntries, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ContentListUpdateRequest {
            fn default() -> Self {
                Self {
                    action: Err("no value supplied for action".to_string()),
                    entries: Err("no value supplied for entries".to_string()),
                }
            }
        }

        impl Web3ContentListUpdateRequest {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3ContentListAction>,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
            pub fn entries<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3ContentListEntries>,
                T::Error: ::std::fmt::Display,
            {
                self.entries = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for entries: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3ContentListUpdateRequest> for super::Web3ContentListUpdateRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ContentListUpdateRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                    entries: value.entries?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ContentListUpdateRequest> for Web3ContentListUpdateRequest {
            fn from(value: super::Web3ContentListUpdateRequest) -> Self {
                Self {
                    action: Ok(value.action),
                    entries: Ok(value.entries),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct Web3CreateRequest {
            description: ::std::result::Result<
                ::std::option::Option<super::Web3Description>,
                ::std::string::String,
            >,
            dnslink: ::std::result::Result<
                ::std::option::Option<super::Web3Dnslink>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::Web3Name, ::std::string::String>,
            target: ::std::result::Result<super::Web3Target, ::std::string::String>,
        }

        impl ::std::default::Default for Web3CreateRequest {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    dnslink: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    target: Err("no value supplied for target".to_string()),
                }
            }
        }

        impl Web3CreateRequest {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Description>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn dnslink<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Dnslink>>,
                T::Error: ::std::fmt::Display,
            {
                self.dnslink = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dnslink: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Name>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn target<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Target>,
                T::Error: ::std::fmt::Display,
            {
                self.target = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for target: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3CreateRequest> for super::Web3CreateRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3CreateRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    dnslink: value.dnslink?,
                    name: value.name?,
                    target: value.target?,
                })
            }
        }

        impl ::std::convert::From<super::Web3CreateRequest> for Web3CreateRequest {
            fn from(value: super::Web3CreateRequest) -> Self {
                Self {
                    description: Ok(value.description),
                    dnslink: Ok(value.dnslink),
                    name: Ok(value.name),
                    target: Ok(value.target),
                }
            }
        }

    ///Specify an optional description of the hostname.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify an optional description of the hostname.",
    ///  "examples": [
    ///    "This is my IPFS gateway."
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 500
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct Web3Description(::std::string::String);

    impl ::std::ops::Deref for Web3Description {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<Web3Description> for ::std::string::String {
        fn from(value: Web3Description) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for Web3Description {
        type Err = crate::web::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            if value.chars().count() > 500usize {
                return Err("longer than 500 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for Web3Description {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Web3Description {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Web3Description {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for Web3Description {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::web::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Specify the identifier of the hostname.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the identifier of the hostname.",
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
    pub struct Web3Identifier(::std::string::String);

    impl ::std::ops::Deref for Web3Identifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<Web3Identifier> for ::std::string::String {
        fn from(value: Web3Identifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for Web3Identifier {
        type Err = crate::web::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for Web3Identifier {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Web3Identifier {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Web3Identifier {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for Web3Identifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::web::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`Web3Messages`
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
    pub struct Web3Messages(pub ::std::vec::Vec<Web3MessagesItem>);

    impl ::std::ops::Deref for Web3Messages {
        type Target = ::std::vec::Vec<Web3MessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<Web3MessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<Web3Messages> for ::std::vec::Vec<Web3MessagesItem> {
        fn from(value: Web3Messages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<Web3MessagesItem>> for Web3Messages {
        fn from(value: ::std::vec::Vec<Web3MessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct Web3MessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for Web3MessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl Web3MessagesItem {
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

        impl ::std::convert::TryFrom<Web3MessagesItem> for super::Web3MessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3MessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::Web3MessagesItem> for Web3MessagesItem {
            fn from(value: super::Web3MessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct Web3ModifyRequest {
            description: ::std::result::Result<
                ::std::option::Option<super::Web3Description>,
                ::std::string::String,
            >,
            dnslink: ::std::result::Result<
                ::std::option::Option<super::Web3Dnslink>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for Web3ModifyRequest {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    dnslink: Ok(Default::default()),
                }
            }
        }

        impl Web3ModifyRequest {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Description>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn dnslink<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Dnslink>>,
                T::Error: ::std::fmt::Display,
            {
                self.dnslink = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dnslink: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3ModifyRequest> for super::Web3ModifyRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ModifyRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    dnslink: value.dnslink?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ModifyRequest> for Web3ModifyRequest {
            fn from(value: super::Web3ModifyRequest) -> Self {
                Self {
                    description: Ok(value.description),
                    dnslink: Ok(value.dnslink),
                }
            }
        }

    ///Specify the hostname that points to the target gateway via CNAME.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specify the hostname that points to the target gateway
    /// via CNAME.",
    ///  "examples": [
    ///    "gateway.example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 255
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct Web3Name(::std::string::String);

    impl ::std::ops::Deref for Web3Name {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<Web3Name> for ::std::string::String {
        fn from(value: Web3Name) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for Web3Name {
        type Err = crate::web::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            if value.chars().count() > 255usize {
                return Err("longer than 255 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for Web3Name {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Web3Name {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Web3Name {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for Web3Name {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::web::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct Web3ResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for Web3ResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl Web3ResultInfo {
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

        impl ::std::convert::TryFrom<Web3ResultInfo> for super::Web3ResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3ResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::Web3ResultInfo> for Web3ResultInfo {
            fn from(value: super::Web3ResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct Web3SingleResponse {
            errors: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            messages: ::std::result::Result<super::Web3Messages, ::std::string::String>,
            result: ::std::result::Result<super::Web3Web3Hostname, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::Web3SingleResponseResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for Web3SingleResponse {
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

        impl Web3SingleResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Messages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Web3Web3Hostname>,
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
                    ::std::option::Option<super::Web3SingleResponseResultInfo>,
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

        impl ::std::convert::TryFrom<Web3SingleResponse> for super::Web3SingleResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3SingleResponse,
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

        impl ::std::convert::From<super::Web3SingleResponse> for Web3SingleResponse {
            fn from(value: super::Web3SingleResponse) -> Self {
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
        pub struct Web3SingleResponseResultInfo {
            subtype_0: ::std::result::Result<
                ::std::option::Option<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
            subtype_1: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for Web3SingleResponseResultInfo {
            fn default() -> Self {
                Self {
                    subtype_0: Ok(Default::default()),
                    subtype_1: Ok(Default::default()),
                }
            }
        }

        impl Web3SingleResponseResultInfo {
            pub fn subtype_0<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_0 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_0: {e}"));
                self
            }
            pub fn subtype_1<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_1 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_1: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3SingleResponseResultInfo> for super::Web3SingleResponseResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3SingleResponseResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    subtype_0: value.subtype_0?,
                    subtype_1: value.subtype_1?,
                })
            }
        }

        impl ::std::convert::From<super::Web3SingleResponseResultInfo> for Web3SingleResponseResultInfo {
            fn from(value: super::Web3SingleResponseResultInfo) -> Self {
                Self {
                    subtype_0: Ok(value.subtype_0),
                    subtype_1: Ok(value.subtype_1),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum Web3Status {
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "pending")]
        Pending,
        #[serde(rename = "deleting")]
        Deleting,
        #[serde(rename = "error")]
        Error,
    }

    impl ::std::fmt::Display for Web3Status {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Active => f.write_str("active"),
                Self::Pending => f.write_str("pending"),
                Self::Deleting => f.write_str("deleting"),
                Self::Error => f.write_str("error"),
            }
        }
    }

    impl ::std::str::FromStr for Web3Status {
        type Err = crate::web::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            match value {
                "active" => Ok(Self::Active),
                "pending" => Ok(Self::Pending),
                "deleting" => Ok(Self::Deleting),
                "error" => Ok(Self::Error),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for Web3Status {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Web3Status {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Web3Status {
        type Error = crate::web::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::web::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`Web3Timestamp`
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
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct Web3Timestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for Web3Timestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<Web3Timestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: Web3Timestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for Web3Timestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for Web3Timestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for Web3Timestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for Web3Timestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for Web3Timestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct Web3Web3Hostname {
            created_on: ::std::result::Result<
                ::std::option::Option<super::Web3Timestamp>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<super::Web3Description>,
                ::std::string::String,
            >,
            dnslink: ::std::result::Result<
                ::std::option::Option<super::Web3Dnslink>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::Web3Identifier>,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<super::Web3Timestamp>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<super::Web3Name>,
                ::std::string::String,
            >,
            status: ::std::result::Result<
                ::std::option::Option<super::Web3Status>,
                ::std::string::String,
            >,
            target: ::std::result::Result<
                ::std::option::Option<super::Web3Target>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for Web3Web3Hostname {
            fn default() -> Self {
                Self {
                    created_on: Ok(Default::default()),
                    description: Ok(Default::default()),
                    dnslink: Ok(Default::default()),
                    id: Ok(Default::default()),
                    modified_on: Ok(Default::default()),
                    name: Ok(Default::default()),
                    status: Ok(Default::default()),
                    target: Ok(Default::default()),
                }
            }
        }

        impl Web3Web3Hostname {
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Timestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Description>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn dnslink<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Dnslink>>,
                T::Error: ::std::fmt::Display,
            {
                self.dnslink = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dnslink: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Identifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Timestamp>>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Name>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Status>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn target<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Web3Target>>,
                T::Error: ::std::fmt::Display,
            {
                self.target = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for target: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Web3Web3Hostname> for super::Web3Web3Hostname {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Web3Web3Hostname,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created_on: value.created_on?,
                    description: value.description?,
                    dnslink: value.dnslink?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    name: value.name?,
                    status: value.status?,
                    target: value.target?,
                })
            }
        }

        impl ::std::convert::From<super::Web3Web3Hostname> for Web3Web3Hostname {
            fn from(value: super::Web3Web3Hostname) -> Self {
                Self {
                    created_on: Ok(value.created_on),
                    description: Ok(value.description),
                    dnslink: Ok(value.dnslink),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    name: Ok(value.name),
                    status: Ok(value.status),
                    target: Ok(value.target),
                }
            }
        }
