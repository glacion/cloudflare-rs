use crate::magic::types::*;

    impl ::std::convert::From<MagicAppBreakoutPreferredWans> for ::std::vec::Vec<MagicIdentifier> {
        fn from(value: MagicAppBreakoutPreferredWans) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<MagicIdentifier>> for MagicAppBreakoutPreferredWans {
        fn from(value: ::std::vec::Vec<MagicIdentifier>) -> Self {
            Self(value)
        }
    }

    ///Identifier
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Identifier",
    ///  "readOnly": true,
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
    pub struct MagicIdentifier(::std::string::String);

    impl ::std::ops::Deref for MagicIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<MagicIdentifier> for ::std::string::String {
        fn from(value: MagicIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for MagicIdentifier {
        type Err = crate::magic::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for MagicIdentifier {
        type Error = crate::magic::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for MagicIdentifier {
        type Error = crate::magic::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for MagicIdentifier {
        type Error = crate::magic::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::magic::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for MagicIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::magic::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct MagicSitesAddSingleRequest {
            connector_id: ::std::result::Result<
                ::std::option::Option<super::MagicConnectorId>,
                ::std::string::String,
            >,
            description: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            ha_mode: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            location: ::std::result::Result<
                ::std::option::Option<super::MagicSiteLocation>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::MagicSiteName, ::std::string::String>,
            secondary_connector_id: ::std::result::Result<
                ::std::option::Option<super::MagicSecondaryConnectorId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MagicSitesAddSingleRequest {
            fn default() -> Self {
                Self {
                    connector_id: Ok(Default::default()),
                    description: Ok(Default::default()),
                    ha_mode: Ok(Default::default()),
                    location: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    secondary_connector_id: Ok(Default::default()),
                }
            }
        }

        impl MagicSitesAddSingleRequest {
            pub fn connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicConnectorId>>,
                T::Error: ::std::fmt::Display,
            {
                self.connector_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for connector_id: {e}"));
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn ha_mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.ha_mode = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ha_mode: {e}"));
                self
            }
            pub fn location<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicSiteLocation>>,
                T::Error: ::std::fmt::Display,
            {
                self.location = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for location: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicSiteName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn secondary_connector_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicSecondaryConnectorId>>,
                T::Error: ::std::fmt::Display,
            {
                self.secondary_connector_id = value.try_into().map_err(|e| {
                    format!("error converting supplied value for secondary_connector_id: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<MagicSitesAddSingleRequest> for super::MagicSitesAddSingleRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MagicSitesAddSingleRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    connector_id: value.connector_id?,
                    description: value.description?,
                    ha_mode: value.ha_mode?,
                    location: value.location?,
                    name: value.name?,
                    secondary_connector_id: value.secondary_connector_id?,
                })
            }
        }

        impl ::std::convert::From<super::MagicSitesAddSingleRequest> for MagicSitesAddSingleRequest {
            fn from(value: super::MagicSitesAddSingleRequest) -> Self {
                Self {
                    connector_id: Ok(value.connector_id),
                    description: Ok(value.description),
                    ha_mode: Ok(value.ha_mode),
                    location: Ok(value.location),
                    name: Ok(value.name),
                    secondary_connector_id: Ok(value.secondary_connector_id),
                }
            }
        }
