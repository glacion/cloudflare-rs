use crate::radar::types::*;

    ///`RadarGetCtTimeseriesDateRangeItem`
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
    pub struct RadarGetCtTimeseriesDateRangeItem(::std::string::String);

    impl ::std::ops::Deref for RadarGetCtTimeseriesDateRangeItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetCtTimeseriesDateRangeItem> for ::std::string::String {
        fn from(value: RadarGetCtTimeseriesDateRangeItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetCtTimeseriesDateRangeItem {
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

    impl ::std::convert::TryFrom<&str> for RadarGetCtTimeseriesDateRangeItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetCtTimeseriesDateRangeItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetCtTimeseriesDateRangeItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetCtTimeseriesDateRangeItem {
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

    ///`RadarGetCtTimeseriesLogItem`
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
    pub struct RadarGetCtTimeseriesLogItem(::std::string::String);

    impl ::std::ops::Deref for RadarGetCtTimeseriesLogItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetCtTimeseriesLogItem> for ::std::string::String {
        fn from(value: RadarGetCtTimeseriesLogItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetCtTimeseriesLogItem {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            if value.chars().count() > 100usize {
                return Err("longer than 100 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarGetCtTimeseriesLogItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetCtTimeseriesLogItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetCtTimeseriesLogItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetCtTimeseriesLogItem {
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

    ///`RadarGetCtTimeseriesLogOperatorItem`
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
    pub struct RadarGetCtTimeseriesLogOperatorItem(::std::string::String);

    impl ::std::ops::Deref for RadarGetCtTimeseriesLogOperatorItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetCtTimeseriesLogOperatorItem> for ::std::string::String {
        fn from(value: RadarGetCtTimeseriesLogOperatorItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetCtTimeseriesLogOperatorItem {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            if value.chars().count() > 100usize {
                return Err("longer than 100 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarGetCtTimeseriesLogOperatorItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetCtTimeseriesLogOperatorItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetCtTimeseriesLogOperatorItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetCtTimeseriesLogOperatorItem {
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

    ///`RadarGetCtTimeseriesTldItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 63,
    ///  "minLength": 2,
    ///  "pattern": "^[a-z0-9](?:[a-z0-9-]*[a-z0-9])$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct RadarGetCtTimeseriesTldItem(::std::string::String);

    impl ::std::ops::Deref for RadarGetCtTimeseriesTldItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<RadarGetCtTimeseriesTldItem> for ::std::string::String {
        fn from(value: RadarGetCtTimeseriesTldItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for RadarGetCtTimeseriesTldItem {
        type Err = crate::radar::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            if value.chars().count() > 63usize {
                return Err("longer than 63 characters".into());
            }
            if value.chars().count() < 2usize {
                return Err("shorter than 2 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9](?:[a-z0-9-]*[a-z0-9])$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9](?:[a-z0-9-]*[a-z0-9])$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for RadarGetCtTimeseriesTldItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for RadarGetCtTimeseriesTldItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for RadarGetCtTimeseriesTldItem {
        type Error = crate::radar::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::radar::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for RadarGetCtTimeseriesTldItem {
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
