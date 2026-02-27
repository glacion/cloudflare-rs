use crate::radar::types::*;

    ///`RadarGetAiBotsTimeseriesCrawlPurposeItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 100
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RadarGetAiBotsTimeseriesCrawlPurposeItem(::std::string::String);

    impl ::std::ops::Deref for RadarGetAiBotsTimeseriesCrawlPurposeItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetAiBotsTimeseriesCrawlPurposeItem> for ::std::string::String {
        fn from(value: RadarGetAiBotsTimeseriesCrawlPurposeItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetAiBotsTimeseriesCrawlPurposeItem {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            if value.chars().count() > 100usize {
                return Err("longer than 100 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarGetAiBotsTimeseriesCrawlPurposeItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetAiBotsTimeseriesCrawlPurposeItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetAiBotsTimeseriesCrawlPurposeItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetAiBotsTimeseriesCrawlPurposeItem {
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

    ///`RadarGetAiBotsTimeseriesDateRangeItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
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
    pub struct RadarGetAiBotsTimeseriesDateRangeItem(::std::string::String);

    impl ::std::ops::Deref for RadarGetAiBotsTimeseriesDateRangeItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetAiBotsTimeseriesDateRangeItem> for ::std::string::String {
        fn from(value: RadarGetAiBotsTimeseriesDateRangeItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetAiBotsTimeseriesDateRangeItem {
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

    impl ::std::convert::TryFrom<&str> for RadarGetAiBotsTimeseriesDateRangeItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetAiBotsTimeseriesDateRangeItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetAiBotsTimeseriesDateRangeItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetAiBotsTimeseriesDateRangeItem {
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

    ///`RadarGetAiBotsTimeseriesIndustryItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 2000
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RadarGetAiBotsTimeseriesIndustryItem(::std::string::String);

    impl ::std::ops::Deref for RadarGetAiBotsTimeseriesIndustryItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetAiBotsTimeseriesIndustryItem> for ::std::string::String {
        fn from(value: RadarGetAiBotsTimeseriesIndustryItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetAiBotsTimeseriesIndustryItem {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            if value.chars().count() > 2000usize {
                return Err("longer than 2000 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarGetAiBotsTimeseriesIndustryItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetAiBotsTimeseriesIndustryItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetAiBotsTimeseriesIndustryItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetAiBotsTimeseriesIndustryItem {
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

    ///`RadarGetAiBotsTimeseriesUserAgentItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 100
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RadarGetAiBotsTimeseriesUserAgentItem(::std::string::String);

    impl ::std::ops::Deref for RadarGetAiBotsTimeseriesUserAgentItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetAiBotsTimeseriesUserAgentItem> for ::std::string::String {
        fn from(value: RadarGetAiBotsTimeseriesUserAgentItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetAiBotsTimeseriesUserAgentItem {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            if value.chars().count() > 100usize {
                return Err("longer than 100 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarGetAiBotsTimeseriesUserAgentItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetAiBotsTimeseriesUserAgentItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetAiBotsTimeseriesUserAgentItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetAiBotsTimeseriesUserAgentItem {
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

    ///`RadarGetAiBotsTimeseriesVerticalItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 2000
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RadarGetAiBotsTimeseriesVerticalItem(::std::string::String);

    impl ::std::ops::Deref for RadarGetAiBotsTimeseriesVerticalItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetAiBotsTimeseriesVerticalItem> for ::std::string::String {
        fn from(value: RadarGetAiBotsTimeseriesVerticalItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetAiBotsTimeseriesVerticalItem {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            if value.chars().count() > 2000usize {
                return Err("longer than 2000 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarGetAiBotsTimeseriesVerticalItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetAiBotsTimeseriesVerticalItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetAiBotsTimeseriesVerticalItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetAiBotsTimeseriesVerticalItem {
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
