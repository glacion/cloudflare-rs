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

        #[derive(Clone, Debug)]
        pub struct MagicCreateRouteRequest {
            description: ::std::result::Result<
                ::std::option::Option<super::MagicDescription>,
                ::std::string::String,
            >,
            nexthop: ::std::result::Result<super::MagicNexthop, ::std::string::String>,
            prefix: ::std::result::Result<super::MagicPrefix, ::std::string::String>,
            priority: ::std::result::Result<super::MagicPriority, ::std::string::String>,
            scope: ::std::result::Result<
                ::std::option::Option<super::MagicScope>,
                ::std::string::String,
            >,
            weight: ::std::result::Result<
                ::std::option::Option<super::MagicWeight>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MagicCreateRouteRequest {
            fn default() -> Self {
                Self {
                    description: Ok(Default::default()),
                    nexthop: Err("no value supplied for nexthop".to_string()),
                    prefix: Err("no value supplied for prefix".to_string()),
                    priority: Err("no value supplied for priority".to_string()),
                    scope: Ok(Default::default()),
                    weight: Ok(Default::default()),
                }
            }
        }

        impl MagicCreateRouteRequest {
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn nexthop<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicNexthop>,
                T::Error: ::std::fmt::Display,
            {
                self.nexthop = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for nexthop: {e}"));
                self
            }
            pub fn prefix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicPrefix>,
                T::Error: ::std::fmt::Display,
            {
                self.prefix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for prefix: {e}"));
                self
            }
            pub fn priority<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicPriority>,
                T::Error: ::std::fmt::Display,
            {
                self.priority = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for priority: {e}"));
                self
            }
            pub fn scope<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicScope>>,
                T::Error: ::std::fmt::Display,
            {
                self.scope = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for scope: {e}"));
                self
            }
            pub fn weight<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicWeight>>,
                T::Error: ::std::fmt::Display,
            {
                self.weight = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for weight: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MagicCreateRouteRequest> for super::MagicCreateRouteRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MagicCreateRouteRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    description: value.description?,
                    nexthop: value.nexthop?,
                    prefix: value.prefix?,
                    priority: value.priority?,
                    scope: value.scope?,
                    weight: value.weight?,
                })
            }
        }

        impl ::std::convert::From<super::MagicCreateRouteRequest> for MagicCreateRouteRequest {
            fn from(value: super::MagicCreateRouteRequest) -> Self {
                Self {
                    description: Ok(value.description),
                    nexthop: Ok(value.nexthop),
                    prefix: Ok(value.prefix),
                    priority: Ok(value.priority),
                    scope: Ok(value.scope),
                    weight: Ok(value.weight),
                }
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
        pub struct MagicRouteDeleteManyRequest {
            routes: ::std::result::Result<
                ::std::vec::Vec<super::MagicRouteDeleteId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MagicRouteDeleteManyRequest {
            fn default() -> Self {
                Self {
                    routes: Err("no value supplied for routes".to_string()),
                }
            }
        }

        impl MagicRouteDeleteManyRequest {
            pub fn routes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MagicRouteDeleteId>>,
                T::Error: ::std::fmt::Display,
            {
                self.routes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for routes: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MagicRouteDeleteManyRequest> for super::MagicRouteDeleteManyRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MagicRouteDeleteManyRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    routes: value.routes?,
                })
            }
        }

        impl ::std::convert::From<super::MagicRouteDeleteManyRequest> for MagicRouteDeleteManyRequest {
            fn from(value: super::MagicRouteDeleteManyRequest) -> Self {
                Self {
                    routes: Ok(value.routes),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MagicRouteUpdateManyRequest {
            routes: ::std::result::Result<
                ::std::vec::Vec<super::MagicRouteUpdateSingleRequest>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MagicRouteUpdateManyRequest {
            fn default() -> Self {
                Self {
                    routes: Err("no value supplied for routes".to_string()),
                }
            }
        }

        impl MagicRouteUpdateManyRequest {
            pub fn routes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<super::MagicRouteUpdateSingleRequest>>,
                T::Error: ::std::fmt::Display,
            {
                self.routes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for routes: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MagicRouteUpdateManyRequest> for super::MagicRouteUpdateManyRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MagicRouteUpdateManyRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    routes: value.routes?,
                })
            }
        }

        impl ::std::convert::From<super::MagicRouteUpdateManyRequest> for MagicRouteUpdateManyRequest {
            fn from(value: super::MagicRouteUpdateManyRequest) -> Self {
                Self {
                    routes: Ok(value.routes),
                }
            }
        }
