use crate::access::types::*;

    impl ::std::convert::From<AccessIdentifier> for AccessAppId {
        fn from(value: AccessIdentifier) -> Self {
            Self::Identifier(value)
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
    pub struct AccessIdentifier(::std::string::String);

    impl ::std::ops::Deref for AccessIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AccessIdentifier> for ::std::string::String {
        fn from(value: AccessIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AccessIdentifier {
        type Err = crate::access::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AccessIdentifier {
        type Error = crate::access::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AccessIdentifier {
        type Error = crate::access::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AccessIdentifier {
        type Error = crate::access::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AccessIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::access::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    impl ::std::convert::From<AccessSchemasIdentifier> for AccessIdentifier {
        fn from(value: AccessSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<AccessIdentifier> for AccessSchemasIdentifier {
        fn from(value: AccessIdentifier) -> Self {
            Self(value)
        }
    }

    ///`AccessTagsCreateTagBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "properties": {
    ///    "name": {
    ///      "$ref": "#/components/schemas/access_tags_components-schemas-name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AccessTagsCreateTagBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<AccessTagsComponentsSchemasName>,
    }

    impl ::std::default::Default for AccessTagsCreateTagBody {
        fn default() -> Self {
            Self {
                name: Default::default(),
            }
        }
    }

    impl AccessTagsCreateTagBody {
        pub fn builder() -> crate::access::builder::AccessTagsCreateTagBody {
            Default::default()
        }
    }
