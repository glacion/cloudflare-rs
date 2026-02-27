use crate::secrets::types::*;

    ///Account Identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Account Identifier",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "985e105f4ecef8ad9ca31a8372d0c353"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct SecretsStoreAccountIdentifier(::std::string::String);

    impl ::std::ops::Deref for SecretsStoreAccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreAccountIdentifier> for ::std::string::String {
        fn from(value: SecretsStoreAccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SecretsStoreAccountIdentifier {
        type Err = crate::secrets::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecretsStoreAccountIdentifier {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SecretsStoreAccountIdentifier {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SecretsStoreAccountIdentifier {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for SecretsStoreAccountIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::secrets::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreApiResponseCollection {
            errors: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreApiResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreApiResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result_info: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecretsStoreApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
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
                    ::std::option::Option<super::SecretsStoreApiResponseCollectionResultInfo>,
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

        impl ::std::convert::TryFrom<SecretsStoreApiResponseCollection>
            for super::SecretsStoreApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreApiResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result_info: value.result_info?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreApiResponseCollection>
            for SecretsStoreApiResponseCollection
        {
            fn from(value: super::SecretsStoreApiResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result_info: Ok(value.result_info),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreApiResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreApiResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SecretsStoreApiResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<SecretsStoreApiResponseCollectionResultInfo>
            for super::SecretsStoreApiResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreApiResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreApiResponseCollectionResultInfo>
            for SecretsStoreApiResponseCollectionResultInfo
        {
            fn from(value: super::SecretsStoreApiResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreApiResponseCommon {
            errors: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecretsStoreApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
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

        impl ::std::convert::TryFrom<SecretsStoreApiResponseCommon>
            for super::SecretsStoreApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreApiResponseCommon> for SecretsStoreApiResponseCommon {
            fn from(value: super::SecretsStoreApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::SecretsStoreApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl SecretsStoreApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::SecretsStoreApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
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

        impl ::std::convert::TryFrom<SecretsStoreApiResponseCommonFailure>
            for super::SecretsStoreApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreApiResponseCommonFailure>
            for SecretsStoreApiResponseCommonFailure
        {
            fn from(value: super::SecretsStoreApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreApiResponseCommonFailureErrorsItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecretsStoreApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl SecretsStoreApiResponseCommonFailureErrorsItem {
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
                        super::SecretsStoreApiResponseCommonFailureErrorsItemSource,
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

        impl ::std::convert::TryFrom<SecretsStoreApiResponseCommonFailureErrorsItem>
            for super::SecretsStoreApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreApiResponseCommonFailureErrorsItem>
            for SecretsStoreApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::SecretsStoreApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreApiResponseCommonFailureErrorsItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecretsStoreApiResponseCommonFailureErrorsItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl SecretsStoreApiResponseCommonFailureErrorsItemSource {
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

        impl ::std::convert::TryFrom<SecretsStoreApiResponseCommonFailureErrorsItemSource>
            for super::SecretsStoreApiResponseCommonFailureErrorsItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreApiResponseCommonFailureErrorsItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreApiResponseCommonFailureErrorsItemSource>
            for SecretsStoreApiResponseCommonFailureErrorsItemSource
        {
            fn from(value: super::SecretsStoreApiResponseCommonFailureErrorsItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SecretsStoreComment(pub ::std::string::String);

    impl ::std::ops::Deref for SecretsStoreComment {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreComment> for ::std::string::String {
        fn from(value: SecretsStoreComment) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecretsStoreComment {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecretsStoreComment {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecretsStoreComment {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreCreateSecretObject {
            comment: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreComment>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::SecretsStoreSecretName, ::std::string::String>,
            scopes: ::std::result::Result<super::SecretsStoreScopes, ::std::string::String>,
            value: ::std::result::Result<super::SecretsStoreValue, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreCreateSecretObject {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    scopes: Err("no value supplied for scopes".to_string()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl SecretsStoreCreateSecretObject {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecretsStoreComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreSecretName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn scopes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreScopes>,
                T::Error: ::std::fmt::Display,
            {
                self.scopes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for scopes: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStoreCreateSecretObject>
            for super::SecretsStoreCreateSecretObject
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreCreateSecretObject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    name: value.name?,
                    scopes: value.scopes?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreCreateSecretObject>
            for SecretsStoreCreateSecretObject
        {
            fn from(value: super::SecretsStoreCreateSecretObject) -> Self {
                Self {
                    comment: Ok(value.comment),
                    name: Ok(value.name),
                    scopes: Ok(value.scopes),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreCreateStoreObject {
            name: ::std::result::Result<super::SecretsStoreStoreName, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreCreateStoreObject {
            fn default() -> Self {
                Self {
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl SecretsStoreCreateStoreObject {
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreStoreName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStoreCreateStoreObject>
            for super::SecretsStoreCreateStoreObject
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreCreateStoreObject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { name: value.name? })
            }
        }

        impl ::std::convert::From<super::SecretsStoreCreateStoreObject> for SecretsStoreCreateStoreObject {
            fn from(value: super::SecretsStoreCreateStoreObject) -> Self {
                Self {
                    name: Ok(value.name),
                }
            }
        }

    ///Whenthe secret was created.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whenthe secret was created.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2023-09-21T18:56:32.624632Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecretsStoreCreated(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for SecretsStoreCreated {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreCreated> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: SecretsStoreCreated) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for SecretsStoreCreated {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecretsStoreCreated {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecretsStoreCreated {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SecretsStoreCreated {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SecretsStoreCreated {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreDeleteSecretObject {
            id: ::std::result::Result<super::SecretsStoreIdentifier, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreDeleteSecretObject {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl SecretsStoreDeleteSecretObject {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStoreDeleteSecretObject>
            for super::SecretsStoreDeleteSecretObject
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreDeleteSecretObject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::SecretsStoreDeleteSecretObject>
            for SecretsStoreDeleteSecretObject
        {
            fn from(value: super::SecretsStoreDeleteSecretObject) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreDuplicateSecretObject {
            comment: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreComment>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::SecretsStoreSecretName, ::std::string::String>,
            scopes: ::std::result::Result<super::SecretsStoreScopes, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreDuplicateSecretObject {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    scopes: Err("no value supplied for scopes".to_string()),
                }
            }
        }

        impl SecretsStoreDuplicateSecretObject {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecretsStoreComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreSecretName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn scopes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreScopes>,
                T::Error: ::std::fmt::Display,
            {
                self.scopes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for scopes: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStoreDuplicateSecretObject>
            for super::SecretsStoreDuplicateSecretObject
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreDuplicateSecretObject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    name: value.name?,
                    scopes: value.scopes?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreDuplicateSecretObject>
            for SecretsStoreDuplicateSecretObject
        {
            fn from(value: super::SecretsStoreDuplicateSecretObject) -> Self {
                Self {
                    comment: Ok(value.comment),
                    name: Ok(value.name),
                    scopes: Ok(value.scopes),
                }
            }
        }

    ///Secret identifier tag.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Secret identifier tag.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "3fd85f74b32742f1bff64a85009dda07"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct SecretsStoreIdentifier(::std::string::String);

    impl ::std::ops::Deref for SecretsStoreIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreIdentifier> for ::std::string::String {
        fn from(value: SecretsStoreIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SecretsStoreIdentifier {
        type Err = crate::secrets::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecretsStoreIdentifier {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SecretsStoreIdentifier {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SecretsStoreIdentifier {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for SecretsStoreIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::secrets::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`SecretsStoreMessages`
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
    pub struct SecretsStoreMessages(pub ::std::vec::Vec<SecretsStoreMessagesItem>);

    impl ::std::ops::Deref for SecretsStoreMessages {
        type Target = ::std::vec::Vec<SecretsStoreMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<SecretsStoreMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreMessages> for ::std::vec::Vec<SecretsStoreMessagesItem> {
        fn from(value: SecretsStoreMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<SecretsStoreMessagesItem>> for SecretsStoreMessages {
        fn from(value: ::std::vec::Vec<SecretsStoreMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreMessagesItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecretsStoreMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl SecretsStoreMessagesItem {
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
                    ::std::option::Option<super::SecretsStoreMessagesItemSource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStoreMessagesItem> for super::SecretsStoreMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreMessagesItem> for SecretsStoreMessagesItem {
            fn from(value: super::SecretsStoreMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreMessagesItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecretsStoreMessagesItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl SecretsStoreMessagesItemSource {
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

        impl ::std::convert::TryFrom<SecretsStoreMessagesItemSource>
            for super::SecretsStoreMessagesItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreMessagesItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreMessagesItemSource>
            for SecretsStoreMessagesItemSource
        {
            fn from(value: super::SecretsStoreMessagesItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

    ///When the secret was modified.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When the secret was modified.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2023-09-21T18:56:32.624632Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecretsStoreModified(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for SecretsStoreModified {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreModified> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: SecretsStoreModified) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for SecretsStoreModified {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecretsStoreModified {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecretsStoreModified {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SecretsStoreModified {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SecretsStoreModified {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecretsStorePatchSecretObject {
            comment: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreComment>,
                ::std::string::String,
            >,
            name: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            scopes: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreScopes>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SecretsStorePatchSecretObject {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    scopes: Ok(Default::default()),
                }
            }
        }

        impl SecretsStorePatchSecretObject {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecretsStoreComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn scopes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecretsStoreScopes>>,
                T::Error: ::std::fmt::Display,
            {
                self.scopes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for scopes: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStorePatchSecretObject>
            for super::SecretsStorePatchSecretObject
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStorePatchSecretObject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    name: value.name?,
                    scopes: value.scopes?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStorePatchSecretObject> for SecretsStorePatchSecretObject {
            fn from(value: super::SecretsStorePatchSecretObject) -> Self {
                Self {
                    comment: Ok(value.comment),
                    name: Ok(value.name),
                    scopes: Ok(value.scopes),
                }
            }
        }

    ///`SecretsStoreQuota`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of secrets the account is entitlted to use",
    ///  "examples": [
    ///    10
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecretsStoreQuota(pub f64);

    impl ::std::ops::Deref for SecretsStoreQuota {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreQuota> for f64 {
        fn from(value: SecretsStoreQuota) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for SecretsStoreQuota {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecretsStoreQuota {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecretsStoreQuota {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SecretsStoreQuota {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SecretsStoreQuota {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreQuotaResponse {
            errors: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreSecretsUsageObject>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreQuotaResponseResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreQuotaResponse {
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

        impl SecretsStoreQuotaResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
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
                    ::std::option::Option<super::SecretsStoreSecretsUsageObject>,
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
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::SecretsStoreQuotaResponseResultInfo>,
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

        impl ::std::convert::TryFrom<SecretsStoreQuotaResponse> for super::SecretsStoreQuotaResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreQuotaResponse,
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

        impl ::std::convert::From<super::SecretsStoreQuotaResponse> for SecretsStoreQuotaResponse {
            fn from(value: super::SecretsStoreQuotaResponse) -> Self {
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
        pub struct SecretsStoreQuotaResponseResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreQuotaResponseResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SecretsStoreQuotaResponseResultInfo {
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

        impl ::std::convert::TryFrom<SecretsStoreQuotaResponseResultInfo>
            for super::SecretsStoreQuotaResponseResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreQuotaResponseResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreQuotaResponseResultInfo>
            for SecretsStoreQuotaResponseResultInfo
        {
            fn from(value: super::SecretsStoreQuotaResponseResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

    ///The list of services that can use this secret.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The list of services that can use this secret.",
    ///  "examples": [
    ///    [
    ///      "workers",
    ///      "ai_gateway",
    ///      "dex",
    ///      "access"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecretsStoreScopes(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for SecretsStoreScopes {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreScopes> for ::std::vec::Vec<::std::string::String> {
        fn from(value: SecretsStoreScopes) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for SecretsStoreScopes {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreSecretObject {
            comment: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreComment>,
                ::std::string::String,
            >,
            created: ::std::result::Result<super::SecretsStoreCreated, ::std::string::String>,
            id: ::std::result::Result<super::SecretsStoreIdentifier, ::std::string::String>,
            modified: ::std::result::Result<super::SecretsStoreModified, ::std::string::String>,
            name: ::std::result::Result<super::SecretsStoreSecretName, ::std::string::String>,
            status: ::std::result::Result<super::SecretsStoreSecretStatus, ::std::string::String>,
            store_id:
                ::std::result::Result<super::SecretsStoreStoreIdentifier, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreSecretObject {
            fn default() -> Self {
                Self {
                    comment: Ok(Default::default()),
                    created: Err("no value supplied for created".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    modified: Err("no value supplied for modified".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    status: Err("no value supplied for status".to_string()),
                    store_id: Err("no value supplied for store_id".to_string()),
                }
            }
        }

        impl SecretsStoreSecretObject {
            pub fn comment<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecretsStoreComment>>,
                T::Error: ::std::fmt::Display,
            {
                self.comment = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for comment: {e}"));
                self
            }
            pub fn created<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreCreated>,
                T::Error: ::std::fmt::Display,
            {
                self.created = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreModified>,
                T::Error: ::std::fmt::Display,
            {
                self.modified = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreSecretName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreSecretStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn store_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreStoreIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.store_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for store_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStoreSecretObject> for super::SecretsStoreSecretObject {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreSecretObject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    comment: value.comment?,
                    created: value.created?,
                    id: value.id?,
                    modified: value.modified?,
                    name: value.name?,
                    status: value.status?,
                    store_id: value.store_id?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreSecretObject> for SecretsStoreSecretObject {
            fn from(value: super::SecretsStoreSecretObject) -> Self {
                Self {
                    comment: Ok(value.comment),
                    created: Ok(value.created),
                    id: Ok(value.id),
                    modified: Ok(value.modified),
                    name: Ok(value.name),
                    status: Ok(value.status),
                    store_id: Ok(value.store_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreSecretResponse {
            errors: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreSecretObject>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreSecretResponseResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreSecretResponse {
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

        impl SecretsStoreSecretResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecretsStoreSecretObject>>,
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
                    ::std::option::Option<super::SecretsStoreSecretResponseResultInfo>,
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

        impl ::std::convert::TryFrom<SecretsStoreSecretResponse> for super::SecretsStoreSecretResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreSecretResponse,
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

        impl ::std::convert::From<super::SecretsStoreSecretResponse> for SecretsStoreSecretResponse {
            fn from(value: super::SecretsStoreSecretResponse) -> Self {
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
        pub struct SecretsStoreSecretResponseResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreSecretResponseResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SecretsStoreSecretResponseResultInfo {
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

        impl ::std::convert::TryFrom<SecretsStoreSecretResponseResultInfo>
            for super::SecretsStoreSecretResponseResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreSecretResponseResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreSecretResponseResultInfo>
            for SecretsStoreSecretResponseResultInfo
        {
            fn from(value: super::SecretsStoreSecretResponseResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum SecretsStoreSecretStatus {
        #[serde(rename = "pending")]
        Pending,
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "deleted")]
        Deleted,
    }

    impl ::std::fmt::Display for SecretsStoreSecretStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Pending => f.write_str("pending"),
                Self::Active => f.write_str("active"),
                Self::Deleted => f.write_str("deleted"),
            }
        }
    }

    impl ::std::str::FromStr for SecretsStoreSecretStatus {
        type Err = crate::secrets::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            match value {
                "pending" => Ok(Self::Pending),
                "active" => Ok(Self::Active),
                "deleted" => Ok(Self::Deleted),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SecretsStoreSecretStatus {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SecretsStoreSecretStatus {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SecretsStoreSecretStatus {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreSecretsResponseCollection {
            errors: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::SecretsStoreSecretObject>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreSecretsResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreSecretsResponseCollection {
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

        impl SecretsStoreSecretsResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::SecretsStoreSecretObject>>,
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
                    ::std::option::Option<super::SecretsStoreSecretsResponseCollectionResultInfo>,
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

        impl ::std::convert::TryFrom<SecretsStoreSecretsResponseCollection>
            for super::SecretsStoreSecretsResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreSecretsResponseCollection,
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

        impl ::std::convert::From<super::SecretsStoreSecretsResponseCollection>
            for SecretsStoreSecretsResponseCollection
        {
            fn from(value: super::SecretsStoreSecretsResponseCollection) -> Self {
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
        pub struct SecretsStoreSecretsResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreSecretsResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SecretsStoreSecretsResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<SecretsStoreSecretsResponseCollectionResultInfo>
            for super::SecretsStoreSecretsResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreSecretsResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreSecretsResponseCollectionResultInfo>
            for SecretsStoreSecretsResponseCollectionResultInfo
        {
            fn from(value: super::SecretsStoreSecretsResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreSecretsUsageObject {
            secrets:
                ::std::result::Result<super::SecretsStoreUsageQuotaObject, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreSecretsUsageObject {
            fn default() -> Self {
                Self {
                    secrets: Err("no value supplied for secrets".to_string()),
                }
            }
        }

        impl SecretsStoreSecretsUsageObject {
            pub fn secrets<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreUsageQuotaObject>,
                T::Error: ::std::fmt::Display,
            {
                self.secrets = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for secrets: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStoreSecretsUsageObject>
            for super::SecretsStoreSecretsUsageObject
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreSecretsUsageObject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    secrets: value.secrets?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreSecretsUsageObject>
            for SecretsStoreSecretsUsageObject
        {
            fn from(value: super::SecretsStoreSecretsUsageObject) -> Self {
                Self {
                    secrets: Ok(value.secrets),
                }
            }
        }

    ///Store Identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Store Identifier",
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
    pub struct SecretsStoreStoreIdentifier(::std::string::String);

    impl ::std::ops::Deref for SecretsStoreStoreIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreStoreIdentifier> for ::std::string::String {
        fn from(value: SecretsStoreStoreIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SecretsStoreStoreIdentifier {
        type Err = crate::secrets::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecretsStoreStoreIdentifier {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SecretsStoreStoreIdentifier {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SecretsStoreStoreIdentifier {
        type Error = crate::secrets::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::secrets::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for SecretsStoreStoreIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::secrets::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreStoreObject {
            created: ::std::result::Result<super::SecretsStoreCreated, ::std::string::String>,
            id: ::std::result::Result<super::SecretsStoreStoreIdentifier, ::std::string::String>,
            modified: ::std::result::Result<super::SecretsStoreModified, ::std::string::String>,
            name: ::std::result::Result<super::SecretsStoreStoreName, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreStoreObject {
            fn default() -> Self {
                Self {
                    created: Err("no value supplied for created".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    modified: Err("no value supplied for modified".to_string()),
                    name: Err("no value supplied for name".to_string()),
                }
            }
        }

        impl SecretsStoreStoreObject {
            pub fn created<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreCreated>,
                T::Error: ::std::fmt::Display,
            {
                self.created = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreStoreIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreModified>,
                T::Error: ::std::fmt::Display,
            {
                self.modified = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreStoreName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStoreStoreObject> for super::SecretsStoreStoreObject {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreStoreObject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    created: value.created?,
                    id: value.id?,
                    modified: value.modified?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreStoreObject> for SecretsStoreStoreObject {
            fn from(value: super::SecretsStoreStoreObject) -> Self {
                Self {
                    created: Ok(value.created),
                    id: Ok(value.id),
                    modified: Ok(value.modified),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreStoreResponse {
            errors: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreStoreObject>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreStoreResponseResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreStoreResponse {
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

        impl SecretsStoreStoreResponse {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::SecretsStoreStoreObject>>,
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
                    ::std::option::Option<super::SecretsStoreStoreResponseResultInfo>,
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

        impl ::std::convert::TryFrom<SecretsStoreStoreResponse> for super::SecretsStoreStoreResponse {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreStoreResponse,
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

        impl ::std::convert::From<super::SecretsStoreStoreResponse> for SecretsStoreStoreResponse {
            fn from(value: super::SecretsStoreStoreResponse) -> Self {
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
        pub struct SecretsStoreStoreResponseResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreStoreResponseResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SecretsStoreStoreResponseResultInfo {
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

        impl ::std::convert::TryFrom<SecretsStoreStoreResponseResultInfo>
            for super::SecretsStoreStoreResponseResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreStoreResponseResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreStoreResponseResultInfo>
            for SecretsStoreStoreResponseResultInfo
        {
            fn from(value: super::SecretsStoreStoreResponseResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreStoresResponseCollection {
            errors: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            messages: ::std::result::Result<super::SecretsStoreMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::SecretsStoreStoreObject>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::SecretsStoreStoresResponseCollectionResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreStoresResponseCollection {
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

        impl SecretsStoreStoresResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::SecretsStoreStoreObject>>,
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
                    ::std::option::Option<super::SecretsStoreStoresResponseCollectionResultInfo>,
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

        impl ::std::convert::TryFrom<SecretsStoreStoresResponseCollection>
            for super::SecretsStoreStoresResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreStoresResponseCollection,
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

        impl ::std::convert::From<super::SecretsStoreStoresResponseCollection>
            for SecretsStoreStoresResponseCollection
        {
            fn from(value: super::SecretsStoreStoresResponseCollection) -> Self {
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
        pub struct SecretsStoreStoresResponseCollectionResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreStoresResponseCollectionResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl SecretsStoreStoresResponseCollectionResultInfo {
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

        impl ::std::convert::TryFrom<SecretsStoreStoresResponseCollectionResultInfo>
            for super::SecretsStoreStoresResponseCollectionResultInfo
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreStoresResponseCollectionResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreStoresResponseCollectionResultInfo>
            for SecretsStoreStoresResponseCollectionResultInfo
        {
            fn from(value: super::SecretsStoreStoresResponseCollectionResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

    ///`SecretsStoreUsage`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of secrets the account is currently using",
    ///  "examples": [
    ///    10
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SecretsStoreUsage(pub f64);

    impl ::std::ops::Deref for SecretsStoreUsage {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreUsage> for f64 {
        fn from(value: SecretsStoreUsage) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for SecretsStoreUsage {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecretsStoreUsage {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for SecretsStoreUsage {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for SecretsStoreUsage {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for SecretsStoreUsage {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct SecretsStoreUsageQuotaObject {
            quota: ::std::result::Result<super::SecretsStoreQuota, ::std::string::String>,
            usage: ::std::result::Result<super::SecretsStoreUsage, ::std::string::String>,
        }

        impl ::std::default::Default for SecretsStoreUsageQuotaObject {
            fn default() -> Self {
                Self {
                    quota: Err("no value supplied for quota".to_string()),
                    usage: Err("no value supplied for usage".to_string()),
                }
            }
        }

        impl SecretsStoreUsageQuotaObject {
            pub fn quota<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreQuota>,
                T::Error: ::std::fmt::Display,
            {
                self.quota = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for quota: {e}"));
                self
            }
            pub fn usage<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::SecretsStoreUsage>,
                T::Error: ::std::fmt::Display,
            {
                self.usage = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for usage: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<SecretsStoreUsageQuotaObject> for super::SecretsStoreUsageQuotaObject {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SecretsStoreUsageQuotaObject,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    quota: value.quota?,
                    usage: value.usage?,
                })
            }
        }

        impl ::std::convert::From<super::SecretsStoreUsageQuotaObject> for SecretsStoreUsageQuotaObject {
            fn from(value: super::SecretsStoreUsageQuotaObject) -> Self {
                Self {
                    quota: Ok(value.quota),
                    usage: Ok(value.usage),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct SecretsStoreValue(pub ::std::string::String);

    impl ::std::ops::Deref for SecretsStoreValue {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SecretsStoreValue> for ::std::string::String {
        fn from(value: SecretsStoreValue) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for SecretsStoreValue {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for SecretsStoreValue {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for SecretsStoreValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
