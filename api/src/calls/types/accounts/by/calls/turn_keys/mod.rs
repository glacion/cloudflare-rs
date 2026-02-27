use crate::calls::types::*;

    ///The account identifier tag.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The account identifier tag.",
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
    pub struct CallsAccountIdentifier(::std::string::String);

    impl ::std::ops::Deref for CallsAccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CallsAccountIdentifier> for ::std::string::String {
        fn from(value: CallsAccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CallsAccountIdentifier {
        type Err = crate::calls::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CallsAccountIdentifier {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CallsAccountIdentifier {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CallsAccountIdentifier {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CallsAccountIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::calls::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CallsTurnKeyEditableFields`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "name": {
    ///      "$ref": "#/components/schemas/calls_turn_key_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsTurnKeyEditableFields {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CallsTurnKeyName>,
    }

    impl ::std::default::Default for CallsTurnKeyEditableFields {
        fn default() -> Self {
            Self {
                name: Default::default(),
            }
        }
    }

    impl CallsTurnKeyEditableFields {
        pub fn builder() -> crate::calls::builder::CallsTurnKeyEditableFields {
            Default::default()
        }
    }
