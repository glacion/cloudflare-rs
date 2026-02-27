use crate::waf::types::*;

    impl ::std::convert::From<WafProductApiBundleCustomScanId> for WafProductApiBundleIdentifier {
        fn from(value: WafProductApiBundleCustomScanId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<WafProductApiBundleIdentifier> for WafProductApiBundleCustomScanId {
        fn from(value: WafProductApiBundleIdentifier) -> Self {
            Self(value)
        }
    }

    impl ::std::convert::From<WafProductApiBundleDetectionId> for WafProductApiBundleIdentifier {
        fn from(value: WafProductApiBundleDetectionId) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<WafProductApiBundleIdentifier> for WafProductApiBundleDetectionId {
        fn from(value: WafProductApiBundleIdentifier) -> Self {
            Self(value)
        }
    }

    ///Defines an identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines an identifier.",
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
    pub struct WafProductApiBundleIdentifier(::std::string::String);

    impl ::std::ops::Deref for WafProductApiBundleIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WafProductApiBundleIdentifier> for ::std::string::String {
        fn from(value: WafProductApiBundleIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for WafProductApiBundleIdentifier {
        type Err = crate::waf::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for WafProductApiBundleIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WafProductApiBundleIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WafProductApiBundleIdentifier {
        type Error = crate::waf::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waf::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WafProductApiBundleIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::waf::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
