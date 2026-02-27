use crate::wor::types::*;

    ///Allows filtering workflows` name.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Allows filtering workflows` name.",
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-zA-Z0-9_][a-zA-Z0-9-_]*$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct WorListWorkflowsSearch(::std::string::String);

    impl ::std::ops::Deref for WorListWorkflowsSearch {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WorListWorkflowsSearch> for ::std::string::String {
        fn from(value: WorListWorkflowsSearch) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for WorListWorkflowsSearch {
        type Err = crate::wor::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::wor::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-zA-Z0-9_][a-zA-Z0-9-_]*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-zA-Z0-9_][a-zA-Z0-9-_]*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for WorListWorkflowsSearch {
        type Error = crate::wor::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::wor::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WorListWorkflowsSearch {
        type Error = crate::wor::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::wor::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WorListWorkflowsSearch {
        type Error = crate::wor::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::wor::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WorListWorkflowsSearch {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::wor::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
