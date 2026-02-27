use crate::smart::types::*;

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
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct SmartshieldIdentifier(::std::string::String);

    impl ::std::ops::Deref for SmartshieldIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<SmartshieldIdentifier> for ::std::string::String {
        fn from(value: SmartshieldIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for SmartshieldIdentifier {
        type Err = crate::smart::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for SmartshieldIdentifier {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SmartshieldIdentifier {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SmartshieldIdentifier {
        type Error = crate::smart::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::smart::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for SmartshieldIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::smart::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct SmartshieldSmartShieldSettingsPatchBody {
            cache_reserve: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSmartShieldSettingsPatchBodyCacheReserve>,
                ::std::string::String,
            >,
            regional_tiered_cache: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache,
                >,
                ::std::string::String,
            >,
            smart_routing: ::std::result::Result<
                ::std::option::Option<super::SmartshieldSmartShieldSettingsPatchBodySmartRouting>,
                ::std::string::String,
            >,
            smart_tiered_cache: ::std::result::Result<
                ::std::option::Option<
                    super::SmartshieldSmartShieldSettingsPatchBodySmartTieredCache,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for SmartshieldSmartShieldSettingsPatchBody {
            fn default() -> Self {
                Self {
                    cache_reserve: Ok(Default::default()),
                    regional_tiered_cache: Ok(Default::default()),
                    smart_routing: Ok(Default::default()),
                    smart_tiered_cache: Ok(Default::default()),
                }
            }
        }

        impl SmartshieldSmartShieldSettingsPatchBody {
            pub fn cache_reserve<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsPatchBodyCacheReserve,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.cache_reserve = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cache_reserve: {e}"));
                self
            }
            pub fn regional_tiered_cache<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsPatchBodyRegionalTieredCache,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.regional_tiered_cache = value.try_into().map_err(|e| {
                    format!("error converting supplied value for regional_tiered_cache: {e}")
                });
                self
            }
            pub fn smart_routing<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsPatchBodySmartRouting,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.smart_routing = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for smart_routing: {e}"));
                self
            }
            pub fn smart_tiered_cache<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::SmartshieldSmartShieldSettingsPatchBodySmartTieredCache,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.smart_tiered_cache = value.try_into().map_err(|e| {
                    format!("error converting supplied value for smart_tiered_cache: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<SmartshieldSmartShieldSettingsPatchBody>
            for super::SmartshieldSmartShieldSettingsPatchBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: SmartshieldSmartShieldSettingsPatchBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cache_reserve: value.cache_reserve?,
                    regional_tiered_cache: value.regional_tiered_cache?,
                    smart_routing: value.smart_routing?,
                    smart_tiered_cache: value.smart_tiered_cache?,
                })
            }
        }

        impl ::std::convert::From<super::SmartshieldSmartShieldSettingsPatchBody>
            for SmartshieldSmartShieldSettingsPatchBody
        {
            fn from(value: super::SmartshieldSmartShieldSettingsPatchBody) -> Self {
                Self {
                    cache_reserve: Ok(value.cache_reserve),
                    regional_tiered_cache: Ok(value.regional_tiered_cache),
                    smart_routing: Ok(value.smart_routing),
                    smart_tiered_cache: Ok(value.smart_tiered_cache),
                }
            }
        }
