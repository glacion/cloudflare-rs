use crate::registrar::types::*;

    #[serde(transparent)]
    pub struct RegistrarApiAddress(pub ::std::string::String);

    impl ::std::ops::Deref for RegistrarApiAddress {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiAddress> for ::std::string::String {
        fn from(value: RegistrarApiAddress) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for RegistrarApiAddress {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiAddress {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for RegistrarApiAddress {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiApiResponseCollection {
            errors: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            messages: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for RegistrarApiApiResponseCollection {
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

        impl RegistrarApiApiResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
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
                    ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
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
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiResultInfo>>,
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

        impl ::std::convert::TryFrom<RegistrarApiApiResponseCollection>
            for super::RegistrarApiApiResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiApiResponseCollection,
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

        impl ::std::convert::From<super::RegistrarApiApiResponseCollection>
            for RegistrarApiApiResponseCollection
        {
            fn from(value: super::RegistrarApiApiResponseCollection) -> Self {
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
        pub struct RegistrarApiApiResponseCommon {
            errors: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            messages: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::RegistrarApiApiResponseCommonResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for RegistrarApiApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl RegistrarApiApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiApiResponseCommonResult>,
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

        impl ::std::convert::TryFrom<RegistrarApiApiResponseCommon>
            for super::RegistrarApiApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiApiResponseCommon> for RegistrarApiApiResponseCommon {
            fn from(value: super::RegistrarApiApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::RegistrarApiApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for RegistrarApiApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl RegistrarApiApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::RegistrarApiApiResponseCommonFailureErrorsItem>,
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
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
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

        impl ::std::convert::TryFrom<RegistrarApiApiResponseCommonFailure>
            for super::RegistrarApiApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiApiResponseCommonFailure>
            for RegistrarApiApiResponseCommonFailure
        {
            fn from(value: super::RegistrarApiApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for RegistrarApiApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl RegistrarApiApiResponseCommonFailureErrorsItem {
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

        impl ::std::convert::TryFrom<RegistrarApiApiResponseCommonFailureErrorsItem>
            for super::RegistrarApiApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiApiResponseCommonFailureErrorsItem>
            for RegistrarApiApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::RegistrarApiApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///`RegistrarApiApiResponseCommonResult`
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
    ///      "items": {
    ///        "type": "object"
    ///      }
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
    pub enum RegistrarApiApiResponseCommonResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>),
        String(::std::string::String),
    }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiApiResponseSingle {
            errors: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            messages: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for RegistrarApiApiResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl RegistrarApiApiResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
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
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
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

        impl ::std::convert::TryFrom<RegistrarApiApiResponseSingle>
            for super::RegistrarApiApiResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiApiResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiApiResponseSingle> for RegistrarApiApiResponseSingle {
            fn from(value: super::RegistrarApiApiResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

    ///Auto-renew controls whether subscription is automatically renewed upon
    /// domain expiration.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Auto-renew controls whether subscription is
    /// automatically renewed upon domain expiration.",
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
    pub struct RegistrarApiAutoRenew(pub bool);

    impl ::std::ops::Deref for RegistrarApiAutoRenew {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiAutoRenew> for bool {
        fn from(value: RegistrarApiAutoRenew) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for RegistrarApiAutoRenew {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiAutoRenew {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiAutoRenew {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for RegistrarApiAutoRenew {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for RegistrarApiAutoRenew {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Shows if a domain is available for transferring into Cloudflare
    /// Registrar.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Shows if a domain is available for transferring into
    /// Cloudflare Registrar.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiAvailable(pub bool);

    impl ::std::ops::Deref for RegistrarApiAvailable {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiAvailable> for bool {
        fn from(value: RegistrarApiAvailable) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for RegistrarApiAvailable {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiAvailable {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiAvailable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for RegistrarApiAvailable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for RegistrarApiAvailable {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Indicates if the domain can be registered as a new domain.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicates if the domain can be registered as a new
    /// domain.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiCanRegister(pub bool);

    impl ::std::ops::Deref for RegistrarApiCanRegister {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiCanRegister> for bool {
        fn from(value: RegistrarApiCanRegister) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for RegistrarApiCanRegister {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiCanRegister {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiCanRegister {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for RegistrarApiCanRegister {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for RegistrarApiCanRegister {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Contact Identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Contact Identifier.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "ea95132c15732412d22c1476fa83f27a"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RegistrarApiContactIdentifier(::std::string::String);

    impl ::std::ops::Deref for RegistrarApiContactIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiContactIdentifier> for ::std::string::String {
        fn from(value: RegistrarApiContactIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RegistrarApiContactIdentifier {
        type Err = crate::registrar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiContactIdentifier {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RegistrarApiContactIdentifier {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RegistrarApiContactIdentifier {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RegistrarApiContactIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::registrar::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiContactProperties {
            address: ::std::result::Result<super::RegistrarApiAddress, ::std::string::String>,
            address2: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiAddress2>,
                ::std::string::String,
            >,
            city: ::std::result::Result<super::RegistrarApiCity, ::std::string::String>,
            country: ::std::result::Result<super::RegistrarApiCountry, ::std::string::String>,
            email: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiEmail>,
                ::std::string::String,
            >,
            fax: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiFax>,
                ::std::string::String,
            >,
            first_name: ::std::result::Result<super::RegistrarApiFirstName, ::std::string::String>,
            id: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiContactIdentifier>,
                ::std::string::String,
            >,
            last_name: ::std::result::Result<super::RegistrarApiLastName, ::std::string::String>,
            organization:
                ::std::result::Result<super::RegistrarApiOrganization, ::std::string::String>,
            phone: ::std::result::Result<super::RegistrarApiTelephone, ::std::string::String>,
            state: ::std::result::Result<super::RegistrarApiState, ::std::string::String>,
            zip: ::std::result::Result<super::RegistrarApiZipcode, ::std::string::String>,
        }

        impl ::std::default::Default for RegistrarApiContactProperties {
            fn default() -> Self {
                Self {
                    address: Err("no value supplied for address".to_string()),
                    address2: Ok(Default::default()),
                    city: Err("no value supplied for city".to_string()),
                    country: Err("no value supplied for country".to_string()),
                    email: Ok(Default::default()),
                    fax: Ok(Default::default()),
                    first_name: Err("no value supplied for first_name".to_string()),
                    id: Ok(Default::default()),
                    last_name: Err("no value supplied for last_name".to_string()),
                    organization: Err("no value supplied for organization".to_string()),
                    phone: Err("no value supplied for phone".to_string()),
                    state: Err("no value supplied for state".to_string()),
                    zip: Err("no value supplied for zip".to_string()),
                }
            }
        }

        impl RegistrarApiContactProperties {
            pub fn address<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiAddress>,
                T::Error: ::std::fmt::Display,
            {
                self.address = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for address: {e}"));
                self
            }
            pub fn address2<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiAddress2>>,
                T::Error: ::std::fmt::Display,
            {
                self.address2 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for address2: {e}"));
                self
            }
            pub fn city<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiCity>,
                T::Error: ::std::fmt::Display,
            {
                self.city = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for city: {e}"));
                self
            }
            pub fn country<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiCountry>,
                T::Error: ::std::fmt::Display,
            {
                self.country = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for country: {e}"));
                self
            }
            pub fn email<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiEmail>>,
                T::Error: ::std::fmt::Display,
            {
                self.email = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for email: {e}"));
                self
            }
            pub fn fax<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiFax>>,
                T::Error: ::std::fmt::Display,
            {
                self.fax = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for fax: {e}"));
                self
            }
            pub fn first_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiFirstName>,
                T::Error: ::std::fmt::Display,
            {
                self.first_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for first_name: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RegistrarApiContactIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn last_name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiLastName>,
                T::Error: ::std::fmt::Display,
            {
                self.last_name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for last_name: {e}"));
                self
            }
            pub fn organization<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiOrganization>,
                T::Error: ::std::fmt::Display,
            {
                self.organization = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for organization: {e}"));
                self
            }
            pub fn phone<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiTelephone>,
                T::Error: ::std::fmt::Display,
            {
                self.phone = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for phone: {e}"));
                self
            }
            pub fn state<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiState>,
                T::Error: ::std::fmt::Display,
            {
                self.state = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for state: {e}"));
                self
            }
            pub fn zip<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiZipcode>,
                T::Error: ::std::fmt::Display,
            {
                self.zip = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for zip: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<RegistrarApiContactProperties>
            for super::RegistrarApiContactProperties
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiContactProperties,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    address: value.address?,
                    address2: value.address2?,
                    city: value.city?,
                    country: value.country?,
                    email: value.email?,
                    fax: value.fax?,
                    first_name: value.first_name?,
                    id: value.id?,
                    last_name: value.last_name?,
                    organization: value.organization?,
                    phone: value.phone?,
                    state: value.state?,
                    zip: value.zip?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiContactProperties> for RegistrarApiContactProperties {
            fn from(value: super::RegistrarApiContactProperties) -> Self {
                Self {
                    address: Ok(value.address),
                    address2: Ok(value.address2),
                    city: Ok(value.city),
                    country: Ok(value.country),
                    email: Ok(value.email),
                    fax: Ok(value.fax),
                    first_name: Ok(value.first_name),
                    id: Ok(value.id),
                    last_name: Ok(value.last_name),
                    organization: Ok(value.organization),
                    phone: Ok(value.phone),
                    state: Ok(value.state),
                    zip: Ok(value.zip),
                }
            }
        }

    ///`RegistrarApiContacts`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/registrar-api_contact_properties"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiContacts(pub RegistrarApiContactProperties);

    impl ::std::ops::Deref for RegistrarApiContacts {
        type Target = RegistrarApiContactProperties;
        fn deref(&self) -> &RegistrarApiContactProperties {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiContacts> for RegistrarApiContactProperties {
        fn from(value: RegistrarApiContacts) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<RegistrarApiContactProperties> for RegistrarApiContacts {
        fn from(value: RegistrarApiContactProperties) -> Self {
            Self(value)
        }
    }

    ///The country in which the user lives.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The country in which the user lives.",
    ///  "examples": [
    ///    "US"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "maxLength": 30
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiCountry(pub ::std::option::Option<RegistrarApiCountryInner>);

    impl ::std::ops::Deref for RegistrarApiCountry {
        type Target = ::std::option::Option<RegistrarApiCountryInner>;
        fn deref(&self) -> &::std::option::Option<RegistrarApiCountryInner> {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiCountry> for ::std::option::Option<RegistrarApiCountryInner> {
        fn from(value: RegistrarApiCountry) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<RegistrarApiCountryInner>> for RegistrarApiCountry {
        fn from(value: ::std::option::Option<RegistrarApiCountryInner>) -> Self {
            Self(value)
        }
    }

    ///The country in which the user lives.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The country in which the user lives.",
    ///  "examples": [
    ///    "US"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 30
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RegistrarApiCountryInner(::std::string::String);

    impl ::std::ops::Deref for RegistrarApiCountryInner {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiCountryInner> for ::std::string::String {
        fn from(value: RegistrarApiCountryInner) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RegistrarApiCountryInner {
        type Err = crate::registrar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            if value.chars().count() > 30usize {
                return Err("longer than 30 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiCountryInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RegistrarApiCountryInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RegistrarApiCountryInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RegistrarApiCountryInner {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::registrar::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Shows time of creation.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Shows time of creation.",
    ///  "examples": [
    ///    "2018-08-28T17:26:26Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiCreatedAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for RegistrarApiCreatedAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiCreatedAt> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: RegistrarApiCreatedAt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for RegistrarApiCreatedAt {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiCreatedAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiCreatedAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for RegistrarApiCreatedAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for RegistrarApiCreatedAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Domain identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Domain identifier.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "ea95132c15732412d22c1476fa83f27a"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RegistrarApiDomainIdentifier(::std::string::String);

    impl ::std::ops::Deref for RegistrarApiDomainIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiDomainIdentifier> for ::std::string::String {
        fn from(value: RegistrarApiDomainIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RegistrarApiDomainIdentifier {
        type Err = crate::registrar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiDomainIdentifier {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RegistrarApiDomainIdentifier {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RegistrarApiDomainIdentifier {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RegistrarApiDomainIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::registrar::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiDomainProperties {
            available: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiAvailable>,
                ::std::string::String,
            >,
            can_register: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiCanRegister>,
                ::std::string::String,
            >,
            created_at: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiCreatedAt>,
                ::std::string::String,
            >,
            current_registrar: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiCurrentRegistrar>,
                ::std::string::String,
            >,
            expires_at: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiExpiresAt>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiDomainIdentifier>,
                ::std::string::String,
            >,
            locked: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiLocked>,
                ::std::string::String,
            >,
            registrant_contact: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiRegistrantContact>,
                ::std::string::String,
            >,
            registry_statuses: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiRegistryStatuses>,
                ::std::string::String,
            >,
            supported_tld: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiSupportedTld>,
                ::std::string::String,
            >,
            transfer_in: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiTransferIn>,
                ::std::string::String,
            >,
            updated_at: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiUpdatedAt>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for RegistrarApiDomainProperties {
            fn default() -> Self {
                Self {
                    available: Ok(Default::default()),
                    can_register: Ok(Default::default()),
                    created_at: Ok(Default::default()),
                    current_registrar: Ok(Default::default()),
                    expires_at: Ok(Default::default()),
                    id: Ok(Default::default()),
                    locked: Ok(Default::default()),
                    registrant_contact: Ok(Default::default()),
                    registry_statuses: Ok(Default::default()),
                    supported_tld: Ok(Default::default()),
                    transfer_in: Ok(Default::default()),
                    updated_at: Ok(Default::default()),
                }
            }
        }

        impl RegistrarApiDomainProperties {
            pub fn available<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiAvailable>>,
                T::Error: ::std::fmt::Display,
            {
                self.available = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for available: {e}"));
                self
            }
            pub fn can_register<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiCanRegister>>,
                T::Error: ::std::fmt::Display,
            {
                self.can_register = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for can_register: {e}"));
                self
            }
            pub fn created_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiCreatedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_at: {e}"));
                self
            }
            pub fn current_registrar<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RegistrarApiCurrentRegistrar>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.current_registrar = value.try_into().map_err(|e| {
                    format!("error converting supplied value for current_registrar: {e}")
                });
                self
            }
            pub fn expires_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiExpiresAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.expires_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for expires_at: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RegistrarApiDomainIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn locked<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiLocked>>,
                T::Error: ::std::fmt::Display,
            {
                self.locked = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for locked: {e}"));
                self
            }
            pub fn registrant_contact<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RegistrarApiRegistrantContact>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.registrant_contact = value.try_into().map_err(|e| {
                    format!("error converting supplied value for registrant_contact: {e}")
                });
                self
            }
            pub fn registry_statuses<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RegistrarApiRegistryStatuses>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.registry_statuses = value.try_into().map_err(|e| {
                    format!("error converting supplied value for registry_statuses: {e}")
                });
                self
            }
            pub fn supported_tld<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiSupportedTld>>,
                T::Error: ::std::fmt::Display,
            {
                self.supported_tld = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for supported_tld: {e}"));
                self
            }
            pub fn transfer_in<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiTransferIn>>,
                T::Error: ::std::fmt::Display,
            {
                self.transfer_in = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for transfer_in: {e}"));
                self
            }
            pub fn updated_at<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiUpdatedAt>>,
                T::Error: ::std::fmt::Display,
            {
                self.updated_at = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for updated_at: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<RegistrarApiDomainProperties> for super::RegistrarApiDomainProperties {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiDomainProperties,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    available: value.available?,
                    can_register: value.can_register?,
                    created_at: value.created_at?,
                    current_registrar: value.current_registrar?,
                    expires_at: value.expires_at?,
                    id: value.id?,
                    locked: value.locked?,
                    registrant_contact: value.registrant_contact?,
                    registry_statuses: value.registry_statuses?,
                    supported_tld: value.supported_tld?,
                    transfer_in: value.transfer_in?,
                    updated_at: value.updated_at?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiDomainProperties> for RegistrarApiDomainProperties {
            fn from(value: super::RegistrarApiDomainProperties) -> Self {
                Self {
                    available: Ok(value.available),
                    can_register: Ok(value.can_register),
                    created_at: Ok(value.created_at),
                    current_registrar: Ok(value.current_registrar),
                    expires_at: Ok(value.expires_at),
                    id: Ok(value.id),
                    locked: Ok(value.locked),
                    registrant_contact: Ok(value.registrant_contact),
                    registry_statuses: Ok(value.registry_statuses),
                    supported_tld: Ok(value.supported_tld),
                    transfer_in: Ok(value.transfer_in),
                    updated_at: Ok(value.updated_at),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiDomainResponseCollection {
            errors: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            messages: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::RegistrarApiDomainProperties>,
                ::std::string::String,
            >,
            result_info: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiResultInfo>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for RegistrarApiDomainResponseCollection {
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

        impl RegistrarApiDomainResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::RegistrarApiDomainProperties>>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn result_info<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiResultInfo>>,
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

        impl ::std::convert::TryFrom<RegistrarApiDomainResponseCollection>
            for super::RegistrarApiDomainResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiDomainResponseCollection,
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

        impl ::std::convert::From<super::RegistrarApiDomainResponseCollection>
            for RegistrarApiDomainResponseCollection
        {
            fn from(value: super::RegistrarApiDomainResponseCollection) -> Self {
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
        pub struct RegistrarApiDomainResponseSingle {
            errors: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            messages: ::std::result::Result<super::RegistrarApiMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for RegistrarApiDomainResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl RegistrarApiDomainResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::RegistrarApiMessages>,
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
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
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

        impl ::std::convert::TryFrom<RegistrarApiDomainResponseSingle>
            for super::RegistrarApiDomainResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiDomainResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiDomainResponseSingle>
            for RegistrarApiDomainResponseSingle
        {
            fn from(value: super::RegistrarApiDomainResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiDomainUpdateProperties {
            auto_renew: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiAutoRenew>,
                ::std::string::String,
            >,
            locked: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiLocked>,
                ::std::string::String,
            >,
            privacy: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiPrivacy>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for RegistrarApiDomainUpdateProperties {
            fn default() -> Self {
                Self {
                    auto_renew: Ok(Default::default()),
                    locked: Ok(Default::default()),
                    privacy: Ok(Default::default()),
                }
            }
        }

        impl RegistrarApiDomainUpdateProperties {
            pub fn auto_renew<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiAutoRenew>>,
                T::Error: ::std::fmt::Display,
            {
                self.auto_renew = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for auto_renew: {e}"));
                self
            }
            pub fn locked<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiLocked>>,
                T::Error: ::std::fmt::Display,
            {
                self.locked = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for locked: {e}"));
                self
            }
            pub fn privacy<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::RegistrarApiPrivacy>>,
                T::Error: ::std::fmt::Display,
            {
                self.privacy = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for privacy: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<RegistrarApiDomainUpdateProperties>
            for super::RegistrarApiDomainUpdateProperties
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiDomainUpdateProperties,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    auto_renew: value.auto_renew?,
                    locked: value.locked?,
                    privacy: value.privacy?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiDomainUpdateProperties>
            for RegistrarApiDomainUpdateProperties
        {
            fn from(value: super::RegistrarApiDomainUpdateProperties) -> Self {
                Self {
                    auto_renew: Ok(value.auto_renew),
                    locked: Ok(value.locked),
                    privacy: Ok(value.privacy),
                }
            }
        }

    ///`RegistrarApiDomains`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/registrar-api_domain_properties"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiDomains(pub RegistrarApiDomainProperties);

    impl ::std::ops::Deref for RegistrarApiDomains {
        type Target = RegistrarApiDomainProperties;
        fn deref(&self) -> &RegistrarApiDomainProperties {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiDomains> for RegistrarApiDomainProperties {
        fn from(value: RegistrarApiDomains) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<RegistrarApiDomainProperties> for RegistrarApiDomains {
        fn from(value: RegistrarApiDomainProperties) -> Self {
            Self(value)
        }
    }

    ///The contact email address of the user.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The contact email address of the user.",
    ///  "examples": [
    ///    "user@example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 90
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RegistrarApiEmail(::std::string::String);

    impl ::std::ops::Deref for RegistrarApiEmail {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiEmail> for ::std::string::String {
        fn from(value: RegistrarApiEmail) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RegistrarApiEmail {
        type Err = crate::registrar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            if value.chars().count() > 90usize {
                return Err("longer than 90 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiEmail {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RegistrarApiEmail {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RegistrarApiEmail {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RegistrarApiEmail {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::registrar::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Shows when domain name registration expires.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Shows when domain name registration expires.",
    ///  "examples": [
    ///    "2019-08-28T23:59:59Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiExpiresAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for RegistrarApiExpiresAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiExpiresAt> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: RegistrarApiExpiresAt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for RegistrarApiExpiresAt {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiExpiresAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiExpiresAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for RegistrarApiExpiresAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for RegistrarApiExpiresAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///User's first name
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "User's first name",
    ///  "examples": [
    ///    "John"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "maxLength": 60
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiFirstName(pub ::std::option::Option<RegistrarApiFirstNameInner>);

    impl ::std::ops::Deref for RegistrarApiFirstName {
        type Target = ::std::option::Option<RegistrarApiFirstNameInner>;
        fn deref(&self) -> &::std::option::Option<RegistrarApiFirstNameInner> {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiFirstName>
        for ::std::option::Option<RegistrarApiFirstNameInner>
    {
        fn from(value: RegistrarApiFirstName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<RegistrarApiFirstNameInner>>
        for RegistrarApiFirstName
    {
        fn from(value: ::std::option::Option<RegistrarApiFirstNameInner>) -> Self {
            Self(value)
        }
    }

    ///User's first name
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "User's first name",
    ///  "examples": [
    ///    "John"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 60
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RegistrarApiFirstNameInner(::std::string::String);

    impl ::std::ops::Deref for RegistrarApiFirstNameInner {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiFirstNameInner> for ::std::string::String {
        fn from(value: RegistrarApiFirstNameInner) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RegistrarApiFirstNameInner {
        type Err = crate::registrar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            if value.chars().count() > 60usize {
                return Err("longer than 60 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiFirstNameInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RegistrarApiFirstNameInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RegistrarApiFirstNameInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RegistrarApiFirstNameInner {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::registrar::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier",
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
    pub struct RegistrarApiIdentifier(::std::string::String);

    impl ::std::ops::Deref for RegistrarApiIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiIdentifier> for ::std::string::String {
        fn from(value: RegistrarApiIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RegistrarApiIdentifier {
        type Err = crate::registrar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiIdentifier {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RegistrarApiIdentifier {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RegistrarApiIdentifier {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RegistrarApiIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::registrar::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///User's last name
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "User's last name",
    ///  "examples": [
    ///    "Appleseed"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "maxLength": 60
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiLastName(pub ::std::option::Option<RegistrarApiLastNameInner>);

    impl ::std::ops::Deref for RegistrarApiLastName {
        type Target = ::std::option::Option<RegistrarApiLastNameInner>;
        fn deref(&self) -> &::std::option::Option<RegistrarApiLastNameInner> {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiLastName>
        for ::std::option::Option<RegistrarApiLastNameInner>
    {
        fn from(value: RegistrarApiLastName) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<RegistrarApiLastNameInner>>
        for RegistrarApiLastName
    {
        fn from(value: ::std::option::Option<RegistrarApiLastNameInner>) -> Self {
            Self(value)
        }
    }

    ///User's last name
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "User's last name",
    ///  "examples": [
    ///    "Appleseed"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 60
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RegistrarApiLastNameInner(::std::string::String);

    impl ::std::ops::Deref for RegistrarApiLastNameInner {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiLastNameInner> for ::std::string::String {
        fn from(value: RegistrarApiLastNameInner) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RegistrarApiLastNameInner {
        type Err = crate::registrar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            if value.chars().count() > 60usize {
                return Err("longer than 60 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiLastNameInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RegistrarApiLastNameInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RegistrarApiLastNameInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RegistrarApiLastNameInner {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::registrar::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Shows whether a registrar lock is in place for a domain.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Shows whether a registrar lock is in place for a
    /// domain.",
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
    pub struct RegistrarApiLocked(pub bool);

    impl ::std::ops::Deref for RegistrarApiLocked {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiLocked> for bool {
        fn from(value: RegistrarApiLocked) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for RegistrarApiLocked {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiLocked {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiLocked {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for RegistrarApiLocked {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for RegistrarApiLocked {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`RegistrarApiMessages`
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
    pub struct RegistrarApiMessages(pub ::std::vec::Vec<RegistrarApiMessagesItem>);

    impl ::std::ops::Deref for RegistrarApiMessages {
        type Target = ::std::vec::Vec<RegistrarApiMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<RegistrarApiMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiMessages> for ::std::vec::Vec<RegistrarApiMessagesItem> {
        fn from(value: RegistrarApiMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<RegistrarApiMessagesItem>> for RegistrarApiMessages {
        fn from(value: ::std::vec::Vec<RegistrarApiMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for RegistrarApiMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl RegistrarApiMessagesItem {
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

        impl ::std::convert::TryFrom<RegistrarApiMessagesItem> for super::RegistrarApiMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiMessagesItem> for RegistrarApiMessagesItem {
            fn from(value: super::RegistrarApiMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiOrganization(pub ::std::string::String);

    impl ::std::ops::Deref for RegistrarApiOrganization {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiOrganization> for ::std::string::String {
        fn from(value: RegistrarApiOrganization) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for RegistrarApiOrganization {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiOrganization {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for RegistrarApiOrganization {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Privacy option controls redacting WHOIS information.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Privacy option controls redacting WHOIS information.",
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
    pub struct RegistrarApiPrivacy(pub bool);

    impl ::std::ops::Deref for RegistrarApiPrivacy {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiPrivacy> for bool {
        fn from(value: RegistrarApiPrivacy) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for RegistrarApiPrivacy {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiPrivacy {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiPrivacy {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for RegistrarApiPrivacy {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for RegistrarApiPrivacy {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Shows contact information for domain registrant.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Shows contact information for domain registrant.",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/registrar-api_contacts"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiRegistrantContact(pub RegistrarApiContacts);

    impl ::std::ops::Deref for RegistrarApiRegistrantContact {
        type Target = RegistrarApiContacts;
        fn deref(&self) -> &RegistrarApiContacts {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiRegistrantContact> for RegistrarApiContacts {
        fn from(value: RegistrarApiRegistrantContact) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<RegistrarApiContacts> for RegistrarApiRegistrantContact {
        fn from(value: RegistrarApiContacts) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for RegistrarApiResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                }
            }
        }

        impl RegistrarApiResultInfo {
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

        impl ::std::convert::TryFrom<RegistrarApiResultInfo> for super::RegistrarApiResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiResultInfo> for RegistrarApiResultInfo {
            fn from(value: super::RegistrarApiResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                }
            }
        }

        #[derive(Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiState(pub ::std::string::String);

    impl ::std::ops::Deref for RegistrarApiState {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiState> for ::std::string::String {
        fn from(value: RegistrarApiState) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::string::String> for RegistrarApiState {
        fn from(value: ::std::string::String) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiState {
        type Err = ::std::convert::Infallible;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::fmt::Display for RegistrarApiState {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Whether a particular TLD is currently supported by Cloudflare Registrar. Refer to [TLD Policies](https://www.cloudflare.com/tld-policies/) for a list of supported TLDs.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether a particular TLD is currently supported by Cloudflare Registrar. Refer to [TLD Policies](https://www.cloudflare.com/tld-policies/) for a list of supported TLDs.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiSupportedTld(pub bool);

    impl ::std::ops::Deref for RegistrarApiSupportedTld {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiSupportedTld> for bool {
        fn from(value: RegistrarApiSupportedTld) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for RegistrarApiSupportedTld {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiSupportedTld {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiSupportedTld {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for RegistrarApiSupportedTld {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for RegistrarApiSupportedTld {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///User's telephone number
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "User's telephone number",
    ///  "examples": [
    ///    "+1 123-123-1234"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "maxLength": 20
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiTelephone(pub ::std::option::Option<RegistrarApiTelephoneInner>);

    impl ::std::ops::Deref for RegistrarApiTelephone {
        type Target = ::std::option::Option<RegistrarApiTelephoneInner>;
        fn deref(&self) -> &::std::option::Option<RegistrarApiTelephoneInner> {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiTelephone>
        for ::std::option::Option<RegistrarApiTelephoneInner>
    {
        fn from(value: RegistrarApiTelephone) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<RegistrarApiTelephoneInner>>
        for RegistrarApiTelephone
    {
        fn from(value: ::std::option::Option<RegistrarApiTelephoneInner>) -> Self {
            Self(value)
        }
    }

    ///User's telephone number
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "User's telephone number",
    ///  "examples": [
    ///    "+1 123-123-1234"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 20
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RegistrarApiTelephoneInner(::std::string::String);

    impl ::std::ops::Deref for RegistrarApiTelephoneInner {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiTelephoneInner> for ::std::string::String {
        fn from(value: RegistrarApiTelephoneInner) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RegistrarApiTelephoneInner {
        type Err = crate::registrar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            if value.chars().count() > 20usize {
                return Err("longer than 20 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiTelephoneInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RegistrarApiTelephoneInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RegistrarApiTelephoneInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RegistrarApiTelephoneInner {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::registrar::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct RegistrarApiTransferIn {
            accept_foa: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiTransferInAcceptFoa>,
                ::std::string::String,
            >,
            approve_transfer: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiTransferInApproveTransfer>,
                ::std::string::String,
            >,
            can_cancel_transfer:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            disable_privacy: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiTransferInDisablePrivacy>,
                ::std::string::String,
            >,
            enter_auth_code: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiTransferInEnterAuthCode>,
                ::std::string::String,
            >,
            unlock_domain: ::std::result::Result<
                ::std::option::Option<super::RegistrarApiTransferInUnlockDomain>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for RegistrarApiTransferIn {
            fn default() -> Self {
                Self {
                    accept_foa: Ok(Default::default()),
                    approve_transfer: Ok(Default::default()),
                    can_cancel_transfer: Ok(Default::default()),
                    disable_privacy: Ok(Default::default()),
                    enter_auth_code: Ok(Default::default()),
                    unlock_domain: Ok(Default::default()),
                }
            }
        }

        impl RegistrarApiTransferIn {
            pub fn accept_foa<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RegistrarApiTransferInAcceptFoa>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.accept_foa = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for accept_foa: {e}"));
                self
            }
            pub fn approve_transfer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RegistrarApiTransferInApproveTransfer>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.approve_transfer = value.try_into().map_err(|e| {
                    format!("error converting supplied value for approve_transfer: {e}")
                });
                self
            }
            pub fn can_cancel_transfer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.can_cancel_transfer = value.try_into().map_err(|e| {
                    format!("error converting supplied value for can_cancel_transfer: {e}")
                });
                self
            }
            pub fn disable_privacy<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RegistrarApiTransferInDisablePrivacy>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.disable_privacy = value.try_into().map_err(|e| {
                    format!("error converting supplied value for disable_privacy: {e}")
                });
                self
            }
            pub fn enter_auth_code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RegistrarApiTransferInEnterAuthCode>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.enter_auth_code = value.try_into().map_err(|e| {
                    format!("error converting supplied value for enter_auth_code: {e}")
                });
                self
            }
            pub fn unlock_domain<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::RegistrarApiTransferInUnlockDomain>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.unlock_domain = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for unlock_domain: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<RegistrarApiTransferIn> for super::RegistrarApiTransferIn {
            type Error = super::error::ConversionError;
            fn try_from(
                value: RegistrarApiTransferIn,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    accept_foa: value.accept_foa?,
                    approve_transfer: value.approve_transfer?,
                    can_cancel_transfer: value.can_cancel_transfer?,
                    disable_privacy: value.disable_privacy?,
                    enter_auth_code: value.enter_auth_code?,
                    unlock_domain: value.unlock_domain?,
                })
            }
        }

        impl ::std::convert::From<super::RegistrarApiTransferIn> for RegistrarApiTransferIn {
            fn from(value: super::RegistrarApiTransferIn) -> Self {
                Self {
                    accept_foa: Ok(value.accept_foa),
                    approve_transfer: Ok(value.approve_transfer),
                    can_cancel_transfer: Ok(value.can_cancel_transfer),
                    disable_privacy: Ok(value.disable_privacy),
                    enter_auth_code: Ok(value.enter_auth_code),
                    unlock_domain: Ok(value.unlock_domain),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum RegistrarApiTransferInAcceptFoa {
        #[serde(rename = "needed")]
        Needed,
        #[serde(rename = "ok")]
        Ok,
    }

    impl ::std::fmt::Display for RegistrarApiTransferInAcceptFoa {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Needed => f.write_str("needed"),
                Self::Ok => f.write_str("ok"),
            }
        }
    }

    impl ::std::str::FromStr for RegistrarApiTransferInAcceptFoa {
        type Err = crate::registrar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            match value {
                "needed" => Ok(Self::Needed),
                "ok" => Ok(Self::Ok),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiTransferInAcceptFoa {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RegistrarApiTransferInAcceptFoa {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RegistrarApiTransferInAcceptFoa {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Last updated.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Last updated.",
    ///  "examples": [
    ///    "2018-08-28T17:26:26Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiUpdatedAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for RegistrarApiUpdatedAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiUpdatedAt> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: RegistrarApiUpdatedAt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for RegistrarApiUpdatedAt {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for RegistrarApiUpdatedAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiUpdatedAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for RegistrarApiUpdatedAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for RegistrarApiUpdatedAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The zipcode or postal code where the user lives.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The zipcode or postal code where the user lives.",
    ///  "examples": [
    ///    "12345"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "maxLength": 20
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct RegistrarApiZipcode(pub ::std::option::Option<RegistrarApiZipcodeInner>);

    impl ::std::ops::Deref for RegistrarApiZipcode {
        type Target = ::std::option::Option<RegistrarApiZipcodeInner>;
        fn deref(&self) -> &::std::option::Option<RegistrarApiZipcodeInner> {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiZipcode> for ::std::option::Option<RegistrarApiZipcodeInner> {
        fn from(value: RegistrarApiZipcode) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<RegistrarApiZipcodeInner>> for RegistrarApiZipcode {
        fn from(value: ::std::option::Option<RegistrarApiZipcodeInner>) -> Self {
            Self(value)
        }
    }

    ///The zipcode or postal code where the user lives.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The zipcode or postal code where the user lives.",
    ///  "examples": [
    ///    "12345"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 20
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RegistrarApiZipcodeInner(::std::string::String);

    impl ::std::ops::Deref for RegistrarApiZipcodeInner {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RegistrarApiZipcodeInner> for ::std::string::String {
        fn from(value: RegistrarApiZipcodeInner) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RegistrarApiZipcodeInner {
        type Err = crate::registrar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            if value.chars().count() > 20usize {
                return Err("longer than 20 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RegistrarApiZipcodeInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RegistrarApiZipcodeInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RegistrarApiZipcodeInner {
        type Error = crate::registrar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::registrar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RegistrarApiZipcodeInner {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::registrar::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
