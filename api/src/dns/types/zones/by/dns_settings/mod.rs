use crate::dns::types::*;

    ///`DnsSettingsDnsSettingsZonePatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-settings_dns-settings-patch"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "nameservers": {
    ///          "description": "Settings determining the nameservers through
    /// which the zone should be available.",
    ///          "type": "object",
    ///          "properties": {
    ///            "ns_set": {
    ///              "description": "Configured nameserver set to be used for
    /// this zone",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "integer",
    ///              "maximum": 5.0,
    ///              "minimum": 1.0,
    ///              "x-auditable": true
    ///            },
    ///            "type": {
    ///              "description": "Nameserver type",
    ///              "examples": [
    ///                "cloudflare.standard"
    ///              ],
    ///              "type": "string",
    ///              "enum": [
    ///                "cloudflare.standard",
    ///                "custom.account",
    ///                "custom.tenant",
    ///                "custom.zone"
    ///              ],
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsSettingsDnsSettingsZonePatch {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub flatten_all_cnames: ::std::option::Option<DnsSettingsFlattenAllCnames>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub foundation_dns: ::std::option::Option<DnsSettingsFoundationDns>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub internal_dns: ::std::option::Option<DnsSettingsInternalDnsBase>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub multi_provider: ::std::option::Option<DnsSettingsMultiProvider>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub nameservers: ::std::option::Option<DnsSettingsDnsSettingsZonePatchNameservers>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ns_ttl: ::std::option::Option<DnsSettingsNsTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub secondary_overrides: ::std::option::Option<DnsSettingsSecondaryOverrides>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub soa: ::std::option::Option<DnsSettingsSoaBase>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub zone_mode: ::std::option::Option<DnsSettingsZoneMode>,
    }

    impl ::std::default::Default for DnsSettingsDnsSettingsZonePatch {
        fn default() -> Self {
            Self {
                flatten_all_cnames: Default::default(),
                foundation_dns: Default::default(),
                internal_dns: Default::default(),
                multi_provider: Default::default(),
                nameservers: Default::default(),
                ns_ttl: Default::default(),
                secondary_overrides: Default::default(),
                soa: Default::default(),
                zone_mode: Default::default(),
            }
        }
    }

    impl DnsSettingsDnsSettingsZonePatch {
        pub fn builder() -> crate::dns::builder::DnsSettingsDnsSettingsZonePatch {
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
    pub struct DnsSettingsIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnsSettingsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsSettingsIdentifier> for ::std::string::String {
        fn from(value: DnsSettingsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsSettingsIdentifier {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsSettingsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsSettingsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsSettingsIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsSettingsIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::dns::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
