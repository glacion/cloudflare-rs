use crate::devices::types::*;

    ///The name of the device settings profile.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The name of the device settings profile.",
    ///  "examples": [
    ///    "Allow Developers"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 100
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct DevicesCreateDeviceSettingsPolicyBodyName(::std::string::String);

    impl ::std::ops::Deref for DevicesCreateDeviceSettingsPolicyBodyName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DevicesCreateDeviceSettingsPolicyBodyName> for ::std::string::String {
        fn from(value: DevicesCreateDeviceSettingsPolicyBodyName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DevicesCreateDeviceSettingsPolicyBodyName {
        type Err = crate::devices::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::devices::types::error::ConversionError> {
            if value.chars().count() > 100usize {
                return Err("longer than 100 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DevicesCreateDeviceSettingsPolicyBodyName {
        type Error = crate::devices::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::devices::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DevicesCreateDeviceSettingsPolicyBodyName {
        type Error = crate::devices::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::devices::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DevicesCreateDeviceSettingsPolicyBodyName {
        type Error = crate::devices::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::devices::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DevicesCreateDeviceSettingsPolicyBodyName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::devices::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`DevicesUpdateDeviceSettingsPolicyBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "allow_mode_switch": {
    ///      "$ref": "#/components/schemas/teams-devices_allow_mode_switch"
    ///    },
    ///    "allow_updates": {
    ///      "$ref": "#/components/schemas/teams-devices_allow_updates"
    ///    },
    ///    "allowed_to_leave": {
    ///      "$ref": "#/components/schemas/teams-devices_allowed_to_leave"
    ///    },
    ///    "auto_connect": {
    ///      "$ref": "#/components/schemas/teams-devices_auto_connect"
    ///    },
    ///    "captive_portal": {
    ///      "$ref": "#/components/schemas/teams-devices_captive_portal"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/teams-devices_schemas-description"
    ///    },
    ///    "disable_auto_fallback": {
    ///      "$ref": "#/components/schemas/teams-devices_disable_auto_fallback"
    ///    },
    ///    "enabled": {
    ///      "description": "Whether the policy will be applied to matching
    /// devices.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "exclude": {
    ///      "$ref": "#/components/schemas/teams-devices_exclude_request"
    ///    },
    ///    "exclude_office_ips": {
    ///      "$ref": "#/components/schemas/teams-devices_exclude_office_ips"
    ///    },
    ///    "include": {
    ///      "$ref": "#/components/schemas/teams-devices_include_request"
    ///    },
    ///    "lan_allow_minutes": {
    ///      "$ref": "#/components/schemas/teams-devices_lan_allow_minutes"
    ///    },
    ///    "lan_allow_subnet_size": {
    ///      "$ref": "#/components/schemas/teams-devices_lan_allow_subnet_size"
    ///    },
    ///    "match": {
    ///      "$ref": "#/components/schemas/teams-devices_schemas-match"
    ///    },
    ///    "name": {
    ///      "description": "The name of the device settings profile.",
    ///      "examples": [
    ///        "Allow Developers"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 100
    ///    },
    ///    "precedence": {
    ///      "$ref": "#/components/schemas/teams-devices_precedence"
    ///    },
    ///    "register_interface_ip_with_dns": {
    ///      "$ref":
    /// "#/components/schemas/teams-devices_register_interface_ip_with_dns"
    ///    },
    ///    "sccm_vpn_boundary_support": {
    ///      "$ref":
    /// "#/components/schemas/teams-devices_sccm_vpn_boundary_support"
    ///    },
    ///    "service_mode_v2": {
    ///      "$ref": "#/components/schemas/teams-devices_service_mode_v2"
    ///    },
    ///    "support_url": {
    ///      "$ref": "#/components/schemas/teams-devices_support_url"
    ///    },
    ///    "switch_locked": {
    ///      "$ref": "#/components/schemas/teams-devices_switch_locked"
    ///    },
    ///    "tunnel_protocol": {
    ///      "$ref": "#/components/schemas/teams-devices_tunnel_protocol"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DevicesUpdateDeviceSettingsPolicyBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allow_mode_switch: ::std::option::Option<TeamsDevicesAllowModeSwitch>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allow_updates: ::std::option::Option<TeamsDevicesAllowUpdates>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allowed_to_leave: ::std::option::Option<TeamsDevicesAllowedToLeave>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub auto_connect: ::std::option::Option<TeamsDevicesAutoConnect>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub captive_portal: ::std::option::Option<TeamsDevicesCaptivePortal>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<TeamsDevicesSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disable_auto_fallback: ::std::option::Option<TeamsDevicesDisableAutoFallback>,
        ///Whether the policy will be applied to matching devices.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub exclude: ::std::option::Option<TeamsDevicesExcludeRequest>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub exclude_office_ips: ::std::option::Option<TeamsDevicesExcludeOfficeIps>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub include: ::std::option::Option<TeamsDevicesIncludeRequest>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lan_allow_minutes: ::std::option::Option<TeamsDevicesLanAllowMinutes>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lan_allow_subnet_size: ::std::option::Option<TeamsDevicesLanAllowSubnetSize>,
        #[serde(
            rename = "match",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub match_: ::std::option::Option<TeamsDevicesSchemasMatch>,
        ///The name of the device settings profile.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<DevicesUpdateDeviceSettingsPolicyBodyName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub precedence: ::std::option::Option<TeamsDevicesPrecedence>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub register_interface_ip_with_dns:
            ::std::option::Option<TeamsDevicesRegisterInterfaceIpWithDns>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sccm_vpn_boundary_support: ::std::option::Option<TeamsDevicesSccmVpnBoundarySupport>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub service_mode_v2: ::std::option::Option<TeamsDevicesServiceModeV2>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub support_url: ::std::option::Option<TeamsDevicesSupportUrl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub switch_locked: ::std::option::Option<TeamsDevicesSwitchLocked>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tunnel_protocol: ::std::option::Option<TeamsDevicesTunnelProtocol>,
    }

    impl ::std::default::Default for DevicesUpdateDeviceSettingsPolicyBody {
        fn default() -> Self {
            Self {
                allow_mode_switch: Default::default(),
                allow_updates: Default::default(),
                allowed_to_leave: Default::default(),
                auto_connect: Default::default(),
                captive_portal: Default::default(),
                description: Default::default(),
                disable_auto_fallback: Default::default(),
                enabled: Default::default(),
                exclude: Default::default(),
                exclude_office_ips: Default::default(),
                include: Default::default(),
                lan_allow_minutes: Default::default(),
                lan_allow_subnet_size: Default::default(),
                match_: Default::default(),
                name: Default::default(),
                precedence: Default::default(),
                register_interface_ip_with_dns: Default::default(),
                sccm_vpn_boundary_support: Default::default(),
                service_mode_v2: Default::default(),
                support_url: Default::default(),
                switch_locked: Default::default(),
                tunnel_protocol: Default::default(),
            }
        }
    }

    impl DevicesUpdateDeviceSettingsPolicyBody {
        pub fn builder() -> crate::devices::builder::DevicesUpdateDeviceSettingsPolicyBody {
            Default::default()
        }
    }

    ///The name of the device settings profile.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The name of the device settings profile.",
    ///  "examples": [
    ///    "Allow Developers"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 100
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct DevicesUpdateDeviceSettingsPolicyBodyName(::std::string::String);

    impl ::std::ops::Deref for DevicesUpdateDeviceSettingsPolicyBodyName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DevicesUpdateDeviceSettingsPolicyBodyName> for ::std::string::String {
        fn from(value: DevicesUpdateDeviceSettingsPolicyBodyName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DevicesUpdateDeviceSettingsPolicyBodyName {
        type Err = crate::devices::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::devices::types::error::ConversionError> {
            if value.chars().count() > 100usize {
                return Err("longer than 100 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DevicesUpdateDeviceSettingsPolicyBodyName {
        type Error = crate::devices::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::devices::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DevicesUpdateDeviceSettingsPolicyBodyName {
        type Error = crate::devices::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::devices::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DevicesUpdateDeviceSettingsPolicyBodyName {
        type Error = crate::devices::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::devices::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DevicesUpdateDeviceSettingsPolicyBodyName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::devices::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
