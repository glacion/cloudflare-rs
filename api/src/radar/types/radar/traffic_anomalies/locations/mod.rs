use crate::radar::types::*;

    ///Filters results by date range.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Filters results by date range.",
    ///  "examples": [
    ///    "7d"
    ///  ],
    ///  "type": "string",
    ///  "pattern":
    /// "^((([1-9]|[1-9][0-9]|[1-2][0-9][0-9]|3[0-5][0-9]|36[0-4])[d](control)?
    /// )|(([1-9]|[1-4][0-9]|5[0-2])[w](control)?))$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RadarGetTrafficAnomaliesTopDateRange(::std::string::String);

    impl ::std::ops::Deref for RadarGetTrafficAnomaliesTopDateRange {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetTrafficAnomaliesTopDateRange> for ::std::string::String {
        fn from(value: RadarGetTrafficAnomaliesTopDateRange) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetTrafficAnomaliesTopDateRange {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(
                || {
                    :: regress :: Regex :: new ("^((([1-9]|[1-9][0-9]|[1-2][0-9][0-9]|3[0-5][0-9]|36[0-4])[d](control)?)|(([1-9]|[1-4][0-9]|5[0-2])[w](control)?))$") . unwrap ()
                },
            );
            if PATTERN.find(value).is_none() {
                return Err ("doesn't match pattern \"^((([1-9]|[1-9][0-9]|[1-2][0-9][0-9]|3[0-5][0-9]|36[0-4])[d](control)?)|(([1-9]|[1-4][0-9]|5[0-2])[w](control)?))$\"" . into ()) ;
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarGetTrafficAnomaliesTopDateRange {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetTrafficAnomaliesTopDateRange {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetTrafficAnomaliesTopDateRange {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetTrafficAnomaliesTopDateRange {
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
