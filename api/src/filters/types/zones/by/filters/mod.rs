use crate::filters::types::*;

    ///The unique identifier of the filter.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier of the filter.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "372e67954025e0ba6aaa6d586b9e0b61"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FiltersListFiltersId(::std::string::String);

    impl ::std::ops::Deref for FiltersListFiltersId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FiltersListFiltersId> for ::std::string::String {
        fn from(value: FiltersListFiltersId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FiltersListFiltersId {
        type Err = crate::filters::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::filters::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FiltersListFiltersId {
        type Error = crate::filters::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::filters::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FiltersListFiltersId {
        type Error = crate::filters::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::filters::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FiltersListFiltersId {
        type Error = crate::filters::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::filters::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FiltersListFiltersId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::filters::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

mod by;

pub use by::*;
