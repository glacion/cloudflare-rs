use crate::zero::types::*;

    ///Provide the identifier string.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Provide the identifier string.",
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
    pub struct ZeroTrustGatewayComponentsSchemasIdentifier(::std::string::String);

    impl ::std::ops::Deref for ZeroTrustGatewayComponentsSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZeroTrustGatewayComponentsSchemasIdentifier> for ::std::string::String {
        fn from(value: ZeroTrustGatewayComponentsSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZeroTrustGatewayComponentsSchemasIdentifier {
        type Err = crate::zero::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZeroTrustGatewayComponentsSchemasIdentifier {
        type Error = crate::zero::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zero::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZeroTrustGatewayComponentsSchemasIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zero::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
