use crate::submit::types::*;

    ///`SubmitAbuseReportAccountId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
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
    pub struct SubmitAbuseReportAccountId(::std::string::String);

    impl ::std::ops::Deref for SubmitAbuseReportAccountId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SubmitAbuseReportAccountId> for ::std::string::String {
        fn from(value: SubmitAbuseReportAccountId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SubmitAbuseReportAccountId {
        type Err = crate::submit::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::submit::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for SubmitAbuseReportAccountId {
        type Error = crate::submit::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::submit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SubmitAbuseReportAccountId {
        type Error = crate::submit::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::submit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SubmitAbuseReportAccountId {
        type Error = crate::submit::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::submit::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for SubmitAbuseReportAccountId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::submit::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
