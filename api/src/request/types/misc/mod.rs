use crate::request::types::*;

    pub enum RequestBodyBuffering {
        #[serde(rename = "none")]
        None,
        #[serde(rename = "standard")]
        Standard,
        #[serde(rename = "full")]
        Full,
    }

    impl ::std::fmt::Display for RequestBodyBuffering {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::None => f.write_str("none"),
                Self::Standard => f.write_str("standard"),
                Self::Full => f.write_str("full"),
            }
        }
    }

    impl ::std::str::FromStr for RequestBodyBuffering {
        type Err = crate::request::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            match value {
                "none" => Ok(Self::None),
                "standard" => Ok(Self::Standard),
                "full" => Ok(Self::Full),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for RequestBodyBuffering {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RequestBodyBuffering {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RequestBodyBuffering {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`RequestReviewAccountId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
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
    pub struct RequestReviewAccountId(::std::string::String);

    impl ::std::ops::Deref for RequestReviewAccountId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RequestReviewAccountId> for ::std::string::String {
        fn from(value: RequestReviewAccountId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RequestReviewAccountId {
        type Err = crate::request::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RequestReviewAccountId {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RequestReviewAccountId {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RequestReviewAccountId {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RequestReviewAccountId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::request::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`RequestTracerAccountIdentifier`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/request-tracer_identifier"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RequestTracerAccountIdentifier(pub RequestTracerIdentifier);

    impl ::std::ops::Deref for RequestTracerAccountIdentifier {
        type Target = RequestTracerIdentifier;
        fn deref(&self) -> &RequestTracerIdentifier {
            &self.0
        }
    }

    impl ::std::convert::From<RequestTracerAccountIdentifier> for RequestTracerIdentifier {
        fn from(value: RequestTracerAccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<RequestTracerIdentifier> for RequestTracerAccountIdentifier {
        fn from(value: RequestTracerIdentifier) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RequestTracerAccountIdentifier {
        type Err = <RequestTracerIdentifier as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for RequestTracerAccountIdentifier {
        type Error = <RequestTracerIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for RequestTracerAccountIdentifier {
        type Error = <RequestTracerIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for RequestTracerAccountIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct RequestTracerApiResponseCommon {
            errors: ::std::result::Result<super::RequestTracerMessages, ::std::string::String>,
            messages: ::std::result::Result<super::RequestTracerMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for RequestTracerApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl RequestTracerApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RequestTracerMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RequestTracerMessages>,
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

        impl ::std::convert::TryFrom<RequestTracerApiResponseCommon>
            for super::RequestTracerApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RequestTracerApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::RequestTracerApiResponseCommon>
            for RequestTracerApiResponseCommon
        {
            fn from(value: super::RequestTracerApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct RequestTracerApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::RequestTracerApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::RequestTracerMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for RequestTracerApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl RequestTracerApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::RequestTracerApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::RequestTracerMessages>,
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

        impl ::std::convert::TryFrom<RequestTracerApiResponseCommonFailure>
            for super::RequestTracerApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RequestTracerApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::RequestTracerApiResponseCommonFailure>
            for RequestTracerApiResponseCommonFailure
        {
            fn from(value: super::RequestTracerApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct RequestTracerApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::RequestTracerApiResponseCommonFailureErrorsItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for RequestTracerApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl RequestTracerApiResponseCommonFailureErrorsItem {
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
                        super::RequestTracerApiResponseCommonFailureErrorsItemSource,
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

        impl ::std::convert::TryFrom<RequestTracerApiResponseCommonFailureErrorsItem>
            for super::RequestTracerApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RequestTracerApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::RequestTracerApiResponseCommonFailureErrorsItem>
            for RequestTracerApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::RequestTracerApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct RequestTracerApiResponseCommonFailureErrorsItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for RequestTracerApiResponseCommonFailureErrorsItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl RequestTracerApiResponseCommonFailureErrorsItemSource {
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

        impl ::std::convert::TryFrom<RequestTracerApiResponseCommonFailureErrorsItemSource>
            for super::RequestTracerApiResponseCommonFailureErrorsItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RequestTracerApiResponseCommonFailureErrorsItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::RequestTracerApiResponseCommonFailureErrorsItemSource>
            for RequestTracerApiResponseCommonFailureErrorsItemSource
        {
            fn from(value: super::RequestTracerApiResponseCommonFailureErrorsItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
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
    pub struct RequestTracerIdentifier(::std::string::String);

    impl ::std::ops::Deref for RequestTracerIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RequestTracerIdentifier> for ::std::string::String {
        fn from(value: RequestTracerIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RequestTracerIdentifier {
        type Err = crate::request::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RequestTracerIdentifier {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RequestTracerIdentifier {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RequestTracerIdentifier {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RequestTracerIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::request::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`RequestTracerMessages`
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
    pub struct RequestTracerMessages(pub ::std::vec::Vec<RequestTracerMessagesItem>);

    impl ::std::ops::Deref for RequestTracerMessages {
        type Target = ::std::vec::Vec<RequestTracerMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<RequestTracerMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<RequestTracerMessages> for ::std::vec::Vec<RequestTracerMessagesItem> {
        fn from(value: RequestTracerMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<RequestTracerMessagesItem>> for RequestTracerMessages {
        fn from(value: ::std::vec::Vec<RequestTracerMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct RequestTracerMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::RequestTracerMessagesItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for RequestTracerMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl RequestTracerMessagesItem {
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
                    ::std::option::Option<super::RequestTracerMessagesItemSource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<RequestTracerMessagesItem> for super::RequestTracerMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RequestTracerMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::RequestTracerMessagesItem> for RequestTracerMessagesItem {
            fn from(value: super::RequestTracerMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct RequestTracerMessagesItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for RequestTracerMessagesItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl RequestTracerMessagesItemSource {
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

        impl ::std::convert::TryFrom<RequestTracerMessagesItemSource>
            for super::RequestTracerMessagesItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RequestTracerMessagesItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::RequestTracerMessagesItemSource>
            for RequestTracerMessagesItemSource
        {
            fn from(value: super::RequestTracerMessagesItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

    ///`RequestTracerTrace`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "description": "List of steps acting on request/response",
    ///    "type": "object",
    ///    "properties": {
    ///      "action": {
    ///        "description": "If step type is rule, then action performed by
    /// this rule",
    ///        "examples": [
    ///          "execute"
    ///        ],
    ///        "type": "string",
    ///        "pattern": "^[a-z_]+$",
    ///        "x-auditable": true
    ///      },
    ///      "action_parameters": {
    ///        "description": "If step type is rule, then action parameters of
    /// this rule as JSON",
    ///        "examples": [
    ///          {
    ///            "id": "4814384a9e5d4991b9815dcfc25d2f1f"
    ///          }
    ///        ],
    ///        "type": "object",
    ///        "x-auditable": true
    ///      },
    ///      "description": {
    ///        "description": "If step type is rule or ruleset, the description
    /// of this entity",
    ///        "examples": [
    ///          "some rule"
    ///        ],
    ///        "type": "string",
    ///        "x-auditable": true
    ///      },
    ///      "expression": {
    ///        "description": "If step type is rule, then expression used to
    /// match for this rule",
    ///        "examples": [
    ///          "ip.src ne 1.1.1.1"
    ///        ],
    ///        "type": "string",
    ///        "x-auditable": true
    ///      },
    ///      "kind": {
    ///        "description": "If step type is ruleset, then kind of this
    /// ruleset",
    ///        "examples": [
    ///          "zone"
    ///        ],
    ///        "type": "string",
    ///        "x-auditable": true
    ///      },
    ///      "matched": {
    ///        "description": "Whether tracing step affected tracing
    /// request/response",
    ///        "examples": [
    ///          true
    ///        ],
    ///        "type": "boolean",
    ///        "x-auditable": true
    ///      },
    ///      "name": {
    ///        "description": "If step type is ruleset, then name of this
    /// ruleset",
    ///        "examples": [
    ///          "some ruleset name"
    ///        ],
    ///        "type": "string",
    ///        "x-auditable": true
    ///      },
    ///      "step_name": {
    ///        "description": "Tracing step identifying name",
    ///        "examples": [
    ///          "rule_id01"
    ///        ],
    ///        "type": "string",
    ///        "x-auditable": true
    ///      },
    ///      "trace": {
    ///        "$ref": "#/components/schemas/request-tracer_trace"
    ///      },
    ///      "type": {
    ///        "description": "Tracing step type",
    ///        "examples": [
    ///          "rule"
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
    pub struct RequestTracerTrace(pub ::std::vec::Vec<RequestTracerTraceItem>);

    impl ::std::ops::Deref for RequestTracerTrace {
        type Target = ::std::vec::Vec<RequestTracerTraceItem>;
        fn deref(&self) -> &::std::vec::Vec<RequestTracerTraceItem> {
            &self.0
        }
    }

    impl ::std::convert::From<RequestTracerTrace> for ::std::vec::Vec<RequestTracerTraceItem> {
        fn from(value: RequestTracerTrace) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<RequestTracerTraceItem>> for RequestTracerTrace {
        fn from(value: ::std::vec::Vec<RequestTracerTraceItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct RequestTracerTraceItem {
            action: ::std::result::Result<
                ::std::option::Option<super::RequestTracerTraceItemAction>,
                ::std::string::String,
            >,
            action_parameters: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            expression: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            kind: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            matched: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            step_name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            trace: ::std::result::Result<
                ::std::option::Option<super::RequestTracerTrace>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for RequestTracerTraceItem {
            fn default() -> Self {
                Self {
                    action: Ok(Default::default()),
                    action_parameters: Ok(Default::default()),
                    description: Ok(Default::default()),
                    expression: Ok(Default::default()),
                    kind: Ok(Default::default()),
                    matched: Ok(Default::default()),
                    name: Ok(Default::default()),
                    step_name: Ok(Default::default()),
                    trace: Ok(Default::default()),
                    type_: Ok(Default::default()),
                }
            }
        }

        impl RequestTracerTraceItem {
            pub fn action<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RequestTracerTraceItemAction>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.action = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for action: {e}"));
                self
            }
            pub fn action_parameters<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.action_parameters = value.try_into().map_err(|e| {
                    format!("error converting supplied value for action_parameters: {e}")
                });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn expression<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.expression = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expression: {e}"));
                self
            }
            pub fn kind<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.kind = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for kind: {e}"));
                self
            }
            pub fn matched<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.matched = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for matched: {e}"));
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
            pub fn step_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.step_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for step_name: {e}"));
                self
            }
            pub fn trace<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RequestTracerTrace>>,
                T::Error: ::std::fmt::Display,
            {
                self.trace = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for trace: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<RequestTracerTraceItem> for super::RequestTracerTraceItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RequestTracerTraceItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    action: value.action?,
                    action_parameters: value.action_parameters?,
                    description: value.description?,
                    expression: value.expression?,
                    kind: value.kind?,
                    matched: value.matched?,
                    name: value.name?,
                    step_name: value.step_name?,
                    trace: value.trace?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::RequestTracerTraceItem> for RequestTracerTraceItem {
            fn from(value: super::RequestTracerTraceItem) -> Self {
                Self {
                    action: Ok(value.action),
                    action_parameters: Ok(value.action_parameters),
                    description: Ok(value.description),
                    expression: Ok(value.expression),
                    kind: Ok(value.kind),
                    matched: Ok(value.matched),
                    name: Ok(value.name),
                    step_name: Ok(value.step_name),
                    trace: Ok(value.trace),
                    type_: Ok(value.type_),
                }
            }
        }

    ///If step type is rule, then action performed by this rule
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If step type is rule, then action performed by this
    /// rule",
    ///  "examples": [
    ///    "execute"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^[a-z_]+$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RequestTracerTraceItemAction(::std::string::String);

    impl ::std::ops::Deref for RequestTracerTraceItemAction {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RequestTracerTraceItemAction> for ::std::string::String {
        fn from(value: RequestTracerTraceItemAction) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RequestTracerTraceItemAction {
        type Err = crate::request::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[a-z_]+$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z_]+$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RequestTracerTraceItemAction {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RequestTracerTraceItemAction {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RequestTracerTraceItemAction {
        type Error = crate::request::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::request::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RequestTracerTraceItemAction {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::request::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
