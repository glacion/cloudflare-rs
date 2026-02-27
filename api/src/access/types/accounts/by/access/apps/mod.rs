use crate::access::types::*;

    impl ::std::convert::From<AccessIdentifier> for AccessAppId {
        fn from(value: AccessIdentifier) -> Self {
            Self::Identifier(value)
        }
    }

    ///`AccessAppRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "title": "Self Hosted Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_self_hosted_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        },
    ///        {
    ///          "$ref":
    /// "#/components/schemas/access_app_req_embedded_scim_config"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "SaaS Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_saas_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        },
    ///        {
    ///          "$ref":
    /// "#/components/schemas/access_app_req_embedded_scim_config"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Browser SSH Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_ssh_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        },
    ///        {
    ///          "$ref":
    /// "#/components/schemas/access_app_req_embedded_scim_config"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Browser VNC Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_vnc_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        },
    ///        {
    ///          "$ref":
    /// "#/components/schemas/access_app_req_embedded_scim_config"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "App Launcher Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_app_launcher_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Device Enrollment Permissions Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_warp_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Browser Isolation Permissions Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_biso_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Gateway Identity Proxy Endpoint Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_proxy_endpoint_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Bookmark application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_bookmark_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Infrastructure application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_infra_props"
    ///        },
    ///        {
    ///          "$ref":
    /// "#/components/schemas/access_infra_app_req_embedded_policies"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Browser RDP Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_rdp_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "MCP Server Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_mcp_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "MCP Server Portal Application",
    ///      "type": "object",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/access_mcp_portal_props"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/access_app_req_embedded_policies"
    ///        }
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AccessAppRequest {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<SelfHostedApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<SaaSApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_2: ::std::option::Option<BrowserSshApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_3: ::std::option::Option<BrowserVncApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_4: ::std::option::Option<AppLauncherApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_5: ::std::option::Option<DeviceEnrollmentPermissionsApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_6: ::std::option::Option<BrowserIsolationPermissionsApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_7: ::std::option::Option<GatewayIdentityProxyEndpointApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_8: ::std::option::Option<BookmarkApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_9: ::std::option::Option<InfrastructureApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_10: ::std::option::Option<BrowserRdpApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_11: ::std::option::Option<McpServerApplication>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_12: ::std::option::Option<McpServerPortalApplication>,
    }

    impl ::std::default::Default for AccessAppRequest {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
                subtype_2: Default::default(),
                subtype_3: Default::default(),
                subtype_4: Default::default(),
                subtype_5: Default::default(),
                subtype_6: Default::default(),
                subtype_7: Default::default(),
                subtype_8: Default::default(),
                subtype_9: Default::default(),
                subtype_10: Default::default(),
                subtype_11: Default::default(),
                subtype_12: Default::default(),
            }
        }
    }

    impl AccessAppRequest {
        pub fn builder() -> crate::access::builder::AccessAppRequest {
            Default::default()
        }
    }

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
    pub struct AccessIdentifier(::std::string::String);

    impl ::std::ops::Deref for AccessIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AccessIdentifier> for ::std::string::String {
        fn from(value: AccessIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AccessIdentifier {
        type Err = crate::access::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AccessIdentifier {
        type Error = crate::access::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AccessIdentifier {
        type Error = crate::access::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AccessIdentifier {
        type Error = crate::access::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::access::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AccessIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::access::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    impl ::std::convert::From<AccessSchemasIdentifier> for AccessIdentifier {
        fn from(value: AccessSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<AccessIdentifier> for AccessSchemasIdentifier {
        fn from(value: AccessIdentifier) -> Self {
            Self(value)
        }
    }
