use crate::magic::types::*;

    ///`MagicAppAddSingleRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "anyOf": [
    ///    {
    ///      "title": "Hostnames",
    ///      "required": [
    ///        "hostnames"
    ///      ]
    ///    },
    ///    {
    ///      "title": "Subnets",
    ///      "required": [
    ///        "ip_subnets"
    ///      ]
    ///    }
    ///  ],
    ///  "required": [
    ///    "name",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "hostnames": {
    ///      "$ref": "#/components/schemas/magic_app_hostnames"
    ///    },
    ///    "ip_subnets": {
    ///      "$ref": "#/components/schemas/magic_app_subnets"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/magic_app_name"
    ///    },
    ///    "type": {
    ///      "$ref": "#/components/schemas/magic_app_type"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum MagicAppAddSingleRequest {
        Variant0 {
            hostnames: MagicAppHostnames,
            name: MagicAppName,
            #[serde(rename = "type")]
            type_: MagicAppType,
        },
        Variant1 {
            ip_subnets: MagicAppSubnets,
            name: MagicAppName,
            #[serde(rename = "type")]
            type_: MagicAppType,
        },
    }

    impl ::std::convert::From<MagicAppBreakoutPreferredWans> for ::std::vec::Vec<MagicIdentifier> {
        fn from(value: MagicAppBreakoutPreferredWans) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<MagicIdentifier>> for MagicAppBreakoutPreferredWans {
        fn from(value: ::std::vec::Vec<MagicIdentifier>) -> Self {
            Self(value)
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
    pub struct MagicIdentifier(::std::string::String);

    impl ::std::ops::Deref for MagicIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<MagicIdentifier> for ::std::string::String {
        fn from(value: MagicIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for MagicIdentifier {
        type Err = crate::magic::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for MagicIdentifier {
        type Error = crate::magic::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for MagicIdentifier {
        type Error = crate::magic::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for MagicIdentifier {
        type Error = crate::magic::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for MagicIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::magic::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
