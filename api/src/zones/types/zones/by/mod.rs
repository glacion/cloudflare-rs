use crate::zones::types::*;

        #[derive(Clone, Debug)]
        pub struct Zones0PatchBody {
            paused: ::std::result::Result<
                ::std::option::Option<super::ZonesPaused>,
                ::std::string::String,
            >,
            plan: ::std::result::Result<
                ::std::option::Option<super::Zones0PatchBodyPlan>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::Zones0PatchBodyType>,
                ::std::string::String,
            >,
            vanity_name_servers: ::std::result::Result<
                ::std::option::Option<super::ZonesVanityNameServers>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for Zones0PatchBody {
            fn default() -> Self {
                Self {
                    paused: Ok(Default::default()),
                    plan: Ok(Default::default()),
                    type_: Ok(Default::default()),
                    vanity_name_servers: Ok(Default::default()),
                }
            }
        }

        impl Zones0PatchBody {
            pub fn paused<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesPaused>>,
                T::Error: ::std::fmt::Display,
            {
                self.paused = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for paused: {e}"));
                self
            }
            pub fn plan<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Zones0PatchBodyPlan>>,
                T::Error: ::std::fmt::Display,
            {
                self.plan = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for plan: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Zones0PatchBodyType>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
            pub fn vanity_name_servers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesVanityNameServers>>,
                T::Error: ::std::fmt::Display,
            {
                self.vanity_name_servers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for vanity_name_servers: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<Zones0PatchBody> for super::Zones0PatchBody {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Zones0PatchBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    paused: value.paused?,
                    plan: value.plan?,
                    type_: value.type_?,
                    vanity_name_servers: value.vanity_name_servers?,
                })
            }
        }

        impl ::std::convert::From<super::Zones0PatchBody> for Zones0PatchBody {
            fn from(value: super::Zones0PatchBody) -> Self {
                Self {
                    paused: Ok(value.paused),
                    plan: Ok(value.plan),
                    type_: Ok(value.type_),
                    vanity_name_servers: Ok(value.vanity_name_servers),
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
    pub struct ZonesIdentifier(::std::string::String);

    impl ::std::ops::Deref for ZonesIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesIdentifier> for ::std::string::String {
        fn from(value: ZonesIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesIdentifier {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesIdentifier {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesIdentifier {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesIdentifier {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::zones::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

mod access;
mod available_plans;
mod available_rate_plans;
mod cache;
mod cloud_connector;
mod firewall;
mod hold;
mod purge_cache;
mod settings;
mod subscription;

pub use access::*;
pub use available_plans::*;
pub use available_rate_plans::*;
pub use cache::*;
pub use cloud_connector::*;
pub use firewall::*;
pub use hold::*;
pub use purge_cache::*;
pub use settings::*;
pub use subscription::*;
