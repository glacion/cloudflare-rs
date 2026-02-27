use crate::magic::types::*;

        #[derive(Clone, Debug)]
        pub struct MagicNetworkMonitoringRulesCreateRulesBody {
            automatic_advertisement: ::std::result::Result<
                ::std::option::Option<super::MagicVisibilityMnmMnmRuleAutomaticAdvertisement>,
                ::std::string::String,
            >,
            bandwidth: ::std::result::Result<
                ::std::option::Option<super::MagicVisibilityMnmMnmRuleBandwidthThreshold>,
                ::std::string::String,
            >,
            duration: ::std::result::Result<
                super::MagicVisibilityMnmMnmRuleDuration,
                ::std::string::String,
            >,
            name:
                ::std::result::Result<super::MagicVisibilityMnmMnmRuleName, ::std::string::String>,
            packet_threshold: ::std::result::Result<
                ::std::option::Option<super::MagicVisibilityMnmMnmRulePacketThreshold>,
                ::std::string::String,
            >,
            prefixes: ::std::result::Result<
                ::std::option::Option<super::MagicVisibilityMnmMnmRuleIpPrefixes>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MagicNetworkMonitoringRulesCreateRulesBody {
            fn default() -> Self {
                Self {
                    automatic_advertisement: Ok(Default::default()),
                    bandwidth: Ok(Default::default()),
                    duration: Err("no value supplied for duration".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    packet_threshold: Ok(Default::default()),
                    prefixes: Ok(Default::default()),
                }
            }
        }

        impl MagicNetworkMonitoringRulesCreateRulesBody {
            pub fn automatic_advertisement<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MagicVisibilityMnmMnmRuleAutomaticAdvertisement>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.automatic_advertisement = value.try_into().map_err(|e| {
                    format!("error converting supplied value for automatic_advertisement: {e}")
                });
                self
            }
            pub fn bandwidth<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MagicVisibilityMnmMnmRuleBandwidthThreshold>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.bandwidth = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bandwidth: {e}"));
                self
            }
            pub fn duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicVisibilityMnmMnmRuleDuration>,
                T::Error: ::std::fmt::Display,
            {
                self.duration = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for duration: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicVisibilityMnmMnmRuleName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn packet_threshold<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MagicVisibilityMnmMnmRulePacketThreshold>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.packet_threshold = value.try_into().map_err(|e| {
                    format!("error converting supplied value for packet_threshold: {e}")
                });
                self
            }
            pub fn prefixes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MagicVisibilityMnmMnmRuleIpPrefixes>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.prefixes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for prefixes: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MagicNetworkMonitoringRulesCreateRulesBody>
            for super::MagicNetworkMonitoringRulesCreateRulesBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MagicNetworkMonitoringRulesCreateRulesBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    automatic_advertisement: value.automatic_advertisement?,
                    bandwidth: value.bandwidth?,
                    duration: value.duration?,
                    name: value.name?,
                    packet_threshold: value.packet_threshold?,
                    prefixes: value.prefixes?,
                })
            }
        }

        impl ::std::convert::From<super::MagicNetworkMonitoringRulesCreateRulesBody>
            for MagicNetworkMonitoringRulesCreateRulesBody
        {
            fn from(value: super::MagicNetworkMonitoringRulesCreateRulesBody) -> Self {
                Self {
                    automatic_advertisement: Ok(value.automatic_advertisement),
                    bandwidth: Ok(value.bandwidth),
                    duration: Ok(value.duration),
                    name: Ok(value.name),
                    packet_threshold: Ok(value.packet_threshold),
                    prefixes: Ok(value.prefixes),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct MagicNetworkMonitoringRulesUpdateRulesBody {
            automatic_advertisement: ::std::result::Result<
                ::std::option::Option<super::MagicVisibilityMnmMnmRuleAutomaticAdvertisement>,
                ::std::string::String,
            >,
            bandwidth: ::std::result::Result<
                ::std::option::Option<super::MagicVisibilityMnmMnmRuleBandwidthThreshold>,
                ::std::string::String,
            >,
            duration: ::std::result::Result<
                super::MagicVisibilityMnmMnmRuleDuration,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::MagicVisibilityMnmRuleIdentifier>,
                ::std::string::String,
            >,
            id: ::std::result::Result<::serde_json::Value, ::std::string::String>,
            name:
                ::std::result::Result<super::MagicVisibilityMnmMnmRuleName, ::std::string::String>,
            packet_threshold: ::std::result::Result<
                ::std::option::Option<super::MagicVisibilityMnmMnmRulePacketThreshold>,
                ::std::string::String,
            >,
            prefixes: ::std::result::Result<
                ::std::option::Option<super::MagicVisibilityMnmMnmRuleIpPrefixes>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for MagicNetworkMonitoringRulesUpdateRulesBody {
            fn default() -> Self {
                Self {
                    automatic_advertisement: Ok(Default::default()),
                    bandwidth: Ok(Default::default()),
                    duration: Err("no value supplied for duration".to_string()),
                    id: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    packet_threshold: Ok(Default::default()),
                    prefixes: Ok(Default::default()),
                }
            }
        }

        impl MagicNetworkMonitoringRulesUpdateRulesBody {
            pub fn automatic_advertisement<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MagicVisibilityMnmMnmRuleAutomaticAdvertisement>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.automatic_advertisement = value.try_into().map_err(|e| {
                    format!("error converting supplied value for automatic_advertisement: {e}")
                });
                self
            }
            pub fn bandwidth<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MagicVisibilityMnmMnmRuleBandwidthThreshold>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.bandwidth = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for bandwidth: {e}"));
                self
            }
            pub fn duration<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicVisibilityMnmMnmRuleDuration>,
                T::Error: ::std::fmt::Display,
            {
                self.duration = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for duration: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MagicVisibilityMnmRuleIdentifier>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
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
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::MagicVisibilityMnmMnmRuleName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn packet_threshold<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MagicVisibilityMnmMnmRulePacketThreshold>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.packet_threshold = value.try_into().map_err(|e| {
                    format!("error converting supplied value for packet_threshold: {e}")
                });
                self
            }
            pub fn prefixes<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::MagicVisibilityMnmMnmRuleIpPrefixes>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.prefixes = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for prefixes: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<MagicNetworkMonitoringRulesUpdateRulesBody>
            for super::MagicNetworkMonitoringRulesUpdateRulesBody
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: MagicNetworkMonitoringRulesUpdateRulesBody,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    automatic_advertisement: value.automatic_advertisement?,
                    bandwidth: value.bandwidth?,
                    duration: value.duration?,
                    id: value.id?,
                    id: value.id?,
                    name: value.name?,
                    packet_threshold: value.packet_threshold?,
                    prefixes: value.prefixes?,
                })
            }
        }

        impl ::std::convert::From<super::MagicNetworkMonitoringRulesUpdateRulesBody>
            for MagicNetworkMonitoringRulesUpdateRulesBody
        {
            fn from(value: super::MagicNetworkMonitoringRulesUpdateRulesBody) -> Self {
                Self {
                    automatic_advertisement: Ok(value.automatic_advertisement),
                    bandwidth: Ok(value.bandwidth),
                    duration: Ok(value.duration),
                    id: Ok(value.id),
                    id: Ok(value.id),
                    name: Ok(value.name),
                    packet_threshold: Ok(value.packet_threshold),
                    prefixes: Ok(value.prefixes),
                }
            }
        }
