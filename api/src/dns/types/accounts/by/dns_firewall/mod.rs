use crate::dns::types::*;

    ///`DnsFirewallDnsFirewallClusterPost`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dns-firewall_dns-firewall-cluster"
    ///    }
    ///  ],
    ///  "required": [
    ///    "name",
    ///    "upstream_ips"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DnsFirewallDnsFirewallClusterPost {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub attack_mitigation: ::std::option::Option<DnsFirewallAttackMitigation>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub deprecate_any_requests: ::std::option::Option<DnsFirewallDeprecateAnyRequests>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ecs_fallback: ::std::option::Option<DnsFirewallEcsFallback>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub maximum_cache_ttl: ::std::option::Option<DnsFirewallMaximumCacheTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub minimum_cache_ttl: ::std::option::Option<DnsFirewallMinimumCacheTtl>,
        pub name: DnsFirewallName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub negative_cache_ttl: ::std::option::Option<DnsFirewallNegativeCacheTtl>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ratelimit: ::std::option::Option<DnsFirewallRatelimit>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retries: ::std::option::Option<DnsFirewallRetries>,
        pub upstream_ips: DnsFirewallUpstreamIps,
    }

    impl DnsFirewallDnsFirewallClusterPost {
        pub fn builder() -> crate::dns::builder::DnsFirewallDnsFirewallClusterPost {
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
    pub struct DnsFirewallIdentifier(::std::string::String);

    impl ::std::ops::Deref for DnsFirewallIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<DnsFirewallIdentifier> for ::std::string::String {
        fn from(value: DnsFirewallIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for DnsFirewallIdentifier {
        type Err = crate::dns::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for DnsFirewallIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for DnsFirewallIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for DnsFirewallIdentifier {
        type Error = crate::dns::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::dns::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for DnsFirewallIdentifier {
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
