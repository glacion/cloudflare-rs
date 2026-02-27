use crate::devices::types::*;

    ///`DevicesCreateDeviceSettingsPolicyBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "match",
    ///    "name",
    ///    "precedence"
    ///  ],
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
    ///      "allOf": [
    ///        {
    ///          "$ref":
    /// "#/components/schemas/teams-devices_schemas-description"
    ///        },
    ///        {}
    ///      ]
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
    pub struct DevicesCreateDeviceSettingsPolicyBody {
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
        #[serde(rename = "match")]
        pub match_: TeamsDevicesSchemasMatch,
        ///The name of the device settings profile.
        pub name: DevicesCreateDeviceSettingsPolicyBodyName,
        pub precedence: TeamsDevicesPrecedence,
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

    impl DevicesCreateDeviceSettingsPolicyBody {
        pub fn builder() -> crate::devices::builder::DevicesCreateDeviceSettingsPolicyBody {
            Default::default()
        }
    }

    ///`DevicesUpdateDefaultDeviceSettingsPolicyBody`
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
    ///    "disable_auto_fallback": {
    ///      "$ref": "#/components/schemas/teams-devices_disable_auto_fallback"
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
    pub struct DevicesUpdateDefaultDeviceSettingsPolicyBody {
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
        pub disable_auto_fallback: ::std::option::Option<TeamsDevicesDisableAutoFallback>,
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

    impl ::std::default::Default for DevicesUpdateDefaultDeviceSettingsPolicyBody {
        fn default() -> Self {
            Self {
                allow_mode_switch: Default::default(),
                allow_updates: Default::default(),
                allowed_to_leave: Default::default(),
                auto_connect: Default::default(),
                captive_portal: Default::default(),
                disable_auto_fallback: Default::default(),
                exclude: Default::default(),
                exclude_office_ips: Default::default(),
                include: Default::default(),
                lan_allow_minutes: Default::default(),
                lan_allow_subnet_size: Default::default(),
                register_interface_ip_with_dns: Default::default(),
                sccm_vpn_boundary_support: Default::default(),
                service_mode_v2: Default::default(),
                support_url: Default::default(),
                switch_locked: Default::default(),
                tunnel_protocol: Default::default(),
            }
        }
    }

    impl DevicesUpdateDefaultDeviceSettingsPolicyBody {
        pub fn builder() -> crate::devices::builder::DevicesUpdateDefaultDeviceSettingsPolicyBody {
            Default::default()
        }
    }
