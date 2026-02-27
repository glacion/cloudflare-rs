use crate::radar::types::*;

    ///Certificate log slug.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Certificate log slug.",
    ///  "examples": [
    ///    "argon2024"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 100
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RadarGetCertificateLogDetailsLogSlug(::std::string::String);

    impl ::std::ops::Deref for RadarGetCertificateLogDetailsLogSlug {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetCertificateLogDetailsLogSlug> for ::std::string::String {
        fn from(value: RadarGetCertificateLogDetailsLogSlug) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetCertificateLogDetailsLogSlug {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            if value.chars().count() > 100usize {
                return Err("longer than 100 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarGetCertificateLogDetailsLogSlug {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetCertificateLogDetailsLogSlug {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetCertificateLogDetailsLogSlug {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetCertificateLogDetailsLogSlug {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::radar::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
