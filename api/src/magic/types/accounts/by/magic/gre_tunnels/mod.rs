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
        pub struct MagicCreateGreTunnelRequest {
            automatic_return_routing: ::std::result::Result<
                ::std::option::Option<super::MagicAutomaticReturnRouting>,
                ::std::string::String,
            >,
            bgp: ::std::result::Result<
                ::std::option::Option<super::MagicBgpConfig>,
                ::std::string::String,
            >,
            cloudflare_gre_endpoint:
                ::std::result::Result<super::MagicCloudflareGreEndpoint, ::std::string::String>,
            customer_gre_endpoint:
                ::std::result::Result<super::MagicCustomerGreEndpoint, ::std::string::String>,
            description: ::std::result::Result<
                ::std::option::Option<super::MagicSchemasDescription>,
                ::std::string::String,
            >,
            health_check: ::std::result::Result<
                ::std::option::Option<super::MagicTunnelHealthCheck>,
                ::std::string::String,
            >,
            interface_address:
                ::std::result::Result<super::MagicInterfaceAddress, ::std::string::String>,
            interface_address6: ::std::result::Result<
                ::std::option::Option<super::MagicInterfaceAddress6>,
                ::std::string::String,
            >,
            mtu: ::std::result::Result<
                ::std::option::Option<super::MagicMtu>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::MagicGreTunnelName, ::std::string::String>,
            ttl: ::std::result::Result<
                ::std::option::Option<super::MagicTtl>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MagicCreateGreTunnelRequest {
            fn default() -> Self {
                Self {
                    automatic_return_routing: Ok(Default::default()),
                    bgp: Ok(Default::default()),
                    cloudflare_gre_endpoint: Err(
                        "no value supplied for cloudflare_gre_endpoint".to_string()
                    ),
                    customer_gre_endpoint: Err(
                        "no value supplied for customer_gre_endpoint".to_string()
                    ),
                    description: Ok(Default::default()),
                    health_check: Ok(Default::default()),
                    interface_address: Err("no value supplied for interface_address".to_string()),
                    interface_address6: Ok(Default::default()),
                    mtu: Ok(Default::default()),
                    name: Err("no value supplied for name".to_string()),
                    ttl: Ok(Default::default()),
                }
            }
        }

        impl MagicCreateGreTunnelRequest {
            pub fn automatic_return_routing<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MagicAutomaticReturnRouting>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.automatic_return_routing = value.try_into().map_err(|e| {
                    format!("error converting supplied value for automatic_return_routing: {e}")
                });
                self
            }
            pub fn bgp<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicBgpConfig>>,
                T::Error: ::std::fmt::Display,
            {
                self.bgp = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bgp: {e}"));
                self
            }
            pub fn cloudflare_gre_endpoint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicCloudflareGreEndpoint>,
                T::Error: ::std::fmt::Display,
            {
                self.cloudflare_gre_endpoint = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cloudflare_gre_endpoint: {e}")
                });
                self
            }
            pub fn customer_gre_endpoint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicCustomerGreEndpoint>,
                T::Error: ::std::fmt::Display,
            {
                self.customer_gre_endpoint = value.try_into().map_err(|e| {
                    format!("error converting supplied value for customer_gre_endpoint: {e}")
                });
                self
            }
            pub fn description<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicSchemasDescription>>,
                T::Error: ::std::fmt::Display,
            {
                self.description = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for description: {e}"));
                self
            }
            pub fn health_check<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicTunnelHealthCheck>>,
                T::Error: ::std::fmt::Display,
            {
                self.health_check = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for health_check: {e}"));
                self
            }
            pub fn interface_address<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicInterfaceAddress>,
                T::Error: ::std::fmt::Display,
            {
                self.interface_address = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interface_address: {e}")
                });
                self
            }
            pub fn interface_address6<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicInterfaceAddress6>>,
                T::Error: ::std::fmt::Display,
            {
                self.interface_address6 = value.try_into().map_err(|e| {
                    format!("error converting supplied value for interface_address6: {e}")
                });
                self
            }
            pub fn mtu<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicMtu>>,
                T::Error: ::std::fmt::Display,
            {
                self.mtu = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for mtu: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicGreTunnelName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn ttl<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::MagicTtl>>,
                T::Error: ::std::fmt::Display,
            {
                self.ttl = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for ttl: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MagicCreateGreTunnelRequest> for super::MagicCreateGreTunnelRequest {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MagicCreateGreTunnelRequest,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    automatic_return_routing: value.automatic_return_routing?,
                    bgp: value.bgp?,
                    cloudflare_gre_endpoint: value.cloudflare_gre_endpoint?,
                    customer_gre_endpoint: value.customer_gre_endpoint?,
                    description: value.description?,
                    health_check: value.health_check?,
                    interface_address: value.interface_address?,
                    interface_address6: value.interface_address6?,
                    mtu: value.mtu?,
                    name: value.name?,
                    ttl: value.ttl?,
                })
            }
        }

        impl ::std::convert::From<super::MagicCreateGreTunnelRequest> for MagicCreateGreTunnelRequest {
            fn from(value: super::MagicCreateGreTunnelRequest) -> Self {
                Self {
                    automatic_return_routing: Ok(value.automatic_return_routing),
                    bgp: Ok(value.bgp),
                    cloudflare_gre_endpoint: Ok(value.cloudflare_gre_endpoint),
                    customer_gre_endpoint: Ok(value.customer_gre_endpoint),
                    description: Ok(value.description),
                    health_check: Ok(value.health_check),
                    interface_address: Ok(value.interface_address),
                    interface_address6: Ok(value.interface_address6),
                    mtu: Ok(value.mtu),
                    name: Ok(value.name),
                    ttl: Ok(value.ttl),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MagicGreTunnelsUpdateMultipleGreTunnelsBody {
            id: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for MagicGreTunnelsUpdateMultipleGreTunnelsBody {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl MagicGreTunnelsUpdateMultipleGreTunnelsBody {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MagicGreTunnelsUpdateMultipleGreTunnelsBody>
            for super::MagicGreTunnelsUpdateMultipleGreTunnelsBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MagicGreTunnelsUpdateMultipleGreTunnelsBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::MagicGreTunnelsUpdateMultipleGreTunnelsBody>
            for MagicGreTunnelsUpdateMultipleGreTunnelsBody
        {
            fn from(value: super::MagicGreTunnelsUpdateMultipleGreTunnelsBody) -> Self {
                Self { id: Ok(value.id) }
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
