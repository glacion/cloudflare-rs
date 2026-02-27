use crate::magic::types::*;

    ///Identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier.",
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
    pub struct MagicVisibilityPcapsIdentifier(::std::string::String);

    impl ::std::ops::Deref for MagicVisibilityPcapsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<MagicVisibilityPcapsIdentifier> for ::std::string::String {
        fn from(value: MagicVisibilityPcapsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for MagicVisibilityPcapsIdentifier {
        type Err = crate::magic::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for MagicVisibilityPcapsIdentifier {
        type Error = crate::magic::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for MagicVisibilityPcapsIdentifier {
        type Error = crate::magic::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for MagicVisibilityPcapsIdentifier {
        type Error = crate::magic::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for MagicVisibilityPcapsIdentifier {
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

    ///`MagicVisibilityPcapsPcapsRequestPcap`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/magic-visibility-pcaps_pcaps_request_simple"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/magic-visibility-pcaps_pcaps_request_full"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum MagicVisibilityPcapsPcapsRequestPcap {
        Simple(MagicVisibilityPcapsPcapsRequestSimple),
        Full(MagicVisibilityPcapsPcapsRequestFull),
    }

mod by;

pub use by::*;
