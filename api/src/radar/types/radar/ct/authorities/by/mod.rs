use crate::radar::types::*;

    ///Certificate authority SHA256 fingerprint.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Certificate authority SHA256 fingerprint.",
    ///  "examples": [
    ///    "24EDD4E503A8D3FDB5FFB4AF66C887359901CBE687A5A0760D10A08EED99A7C3"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^[A-F0-9]{64}$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RadarGetCertificateAuthorityDetailsCaSlug(::std::string::String);

    impl ::std::ops::Deref for RadarGetCertificateAuthorityDetailsCaSlug {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetCertificateAuthorityDetailsCaSlug> for ::std::string::String {
        fn from(value: RadarGetCertificateAuthorityDetailsCaSlug) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetCertificateAuthorityDetailsCaSlug {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[A-F0-9]{64}$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[A-F0-9]{64}$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarGetCertificateAuthorityDetailsCaSlug {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetCertificateAuthorityDetailsCaSlug {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetCertificateAuthorityDetailsCaSlug {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetCertificateAuthorityDetailsCaSlug {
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
