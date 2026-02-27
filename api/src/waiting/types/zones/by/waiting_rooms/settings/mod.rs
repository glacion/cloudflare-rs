use crate::waiting::types::*;

    ///Identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier.",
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
    pub struct WaitingroomIdentifier(::std::string::String);

    impl ::std::ops::Deref for WaitingroomIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<WaitingroomIdentifier> for ::std::string::String {
        fn from(value: WaitingroomIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for WaitingroomIdentifier {
        type Err = crate::waiting::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for WaitingroomIdentifier {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for WaitingroomIdentifier {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for WaitingroomIdentifier {
        type Error = crate::waiting::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::waiting::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for WaitingroomIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::waiting::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct WaitingroomZoneSettings {
            search_engine_crawler_bypass: ::std::result::Result<
                ::std::option::Option<super::WaitingroomSearchEngineCrawlerBypass>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for WaitingroomZoneSettings {
            fn default() -> Self {
                Self {
                    search_engine_crawler_bypass: Ok(Default::default()),
                }
            }
        }

        impl WaitingroomZoneSettings {
            pub fn search_engine_crawler_bypass<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::WaitingroomSearchEngineCrawlerBypass>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.search_engine_crawler_bypass = value.try_into().map_err(|e| {
                    format!("error converting supplied value for search_engine_crawler_bypass: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<WaitingroomZoneSettings> for super::WaitingroomZoneSettings {
            type Error = super::error::ConversionError;
            fn try_from(
                value: WaitingroomZoneSettings,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    search_engine_crawler_bypass: value.search_engine_crawler_bypass?,
                })
            }
        }

        impl ::std::convert::From<super::WaitingroomZoneSettings> for WaitingroomZoneSettings {
            fn from(value: super::WaitingroomZoneSettings) -> Self {
                Self {
                    search_engine_crawler_bypass: Ok(value.search_engine_crawler_bypass),
                }
            }
        }
