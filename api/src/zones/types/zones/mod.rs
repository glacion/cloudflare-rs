use crate::zones::types::*;

    ///An account Name. Optional filter operators can be provided to extend
    /// refine the search:
    ///  * `equal` (default)
    ///  * `not_equal`
    ///  * `starts_with`
    ///  * `ends_with`
    ///  * `contains`
    ///  * `starts_with_case_sensitive`
    ///  * `ends_with_case_sensitive`
    ///  * `contains_case_sensitive`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An account Name. Optional filter operators can be
    /// provided to extend refine the search:\n  * `equal` (default)\n  *
    /// `not_equal`\n  * `starts_with`\n  * `ends_with`\n  * `contains`\n  *
    /// `starts_with_case_sensitive`\n  * `ends_with_case_sensitive`\n  *
    /// `contains_case_sensitive`\n",
    ///  "type": "string",
    ///  "maxLength": 253
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesGetAccountName(::std::string::String);

    impl ::std::ops::Deref for ZonesGetAccountName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesGetAccountName> for ::std::string::String {
        fn from(value: ZonesGetAccountName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesGetAccountName {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() > 253usize {
                return Err("longer than 253 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesGetAccountName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesGetAccountName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesGetAccountName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesGetAccountName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zones::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///A domain name. Optional filter operators can be provided to extend
    /// refine the search:
    ///  * `equal` (default)
    ///  * `not_equal`
    ///  * `starts_with`
    ///  * `ends_with`
    ///  * `contains`
    ///  * `starts_with_case_sensitive`
    ///  * `ends_with_case_sensitive`
    ///  * `contains_case_sensitive`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A domain name. Optional filter operators can be
    /// provided to extend refine the search:\n  * `equal` (default)\n  *
    /// `not_equal`\n  * `starts_with`\n  * `ends_with`\n  * `contains`\n  *
    /// `starts_with_case_sensitive`\n  * `ends_with_case_sensitive`\n  *
    /// `contains_case_sensitive`\n",
    ///  "type": "string",
    ///  "maxLength": 253
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesGetName(::std::string::String);

    impl ::std::ops::Deref for ZonesGetName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesGetName> for ::std::string::String {
        fn from(value: ZonesGetName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesGetName {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() > 253usize {
                return Err("longer than 253 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesGetName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesGetName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesGetName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesGetName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zones::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesPostBody {
            account: ::std::result::Result<super::ZonesPostBodyAccount, ::std::string::String>,
            name: ::std::result::Result<super::ZonesName, ::std::string::String>,
            type_: ::std::result::Result<
                ::std::option::Option<super::ZonesType>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesPostBody {
            fn default() -> Self {
                Self {
                    account: Err("no value supplied for account".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    type_: Ok(Default::default()),
                }
            }
        }

        impl ZonesPostBody {
            pub fn account<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesPostBodyAccount>,
                T::Error: ::std::fmt::Display,
            {
                self.account = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesType>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesPostBody> for super::ZonesPostBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesPostBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account: value.account?,
                    name: value.name?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesPostBody> for ZonesPostBody {
            fn from(value: super::ZonesPostBody) -> Self {
                Self {
                    account: Ok(value.account),
                    name: Ok(value.name),
                    type_: Ok(value.type_),
                }
            }
        }

mod by;

pub use by::*;
