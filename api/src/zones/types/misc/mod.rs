use crate::zones::types::*;

        #[derive(Clone, Debug)]
        pub struct Zones0PatchBodyPlan {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for Zones0PatchBodyPlan {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl Zones0PatchBodyPlan {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Zones0PatchBodyPlan> for super::Zones0PatchBodyPlan {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Zones0PatchBodyPlan,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::Zones0PatchBodyPlan> for Zones0PatchBodyPlan {
            fn from(value: super::Zones0PatchBodyPlan) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
    pub enum Zones0PatchBodyType {
        #[serde(rename = "full")]
        Full,
        #[serde(rename = "partial")]
        Partial,
        #[serde(rename = "secondary")]
        Secondary,
        #[serde(rename = "internal")]
        Internal,
    }

    impl ::std::fmt::Display for Zones0PatchBodyType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Full => f.write_str("full"),
                Self::Partial => f.write_str("partial"),
                Self::Secondary => f.write_str("secondary"),
                Self::Internal => f.write_str("internal"),
            }
        }
    }

    impl ::std::str::FromStr for Zones0PatchBodyType {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "full" => Ok(Self::Full),
                "partial" => Ok(Self::Partial),
                "secondary" => Ok(Self::Secondary),
                "internal" => Ok(Self::Internal),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for Zones0PatchBodyType {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Zones0PatchBodyType {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Zones0PatchBodyType {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct Zones0rtt {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::Zones0rttId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::Zones0rttValue, ::std::string::String>,
        }

        impl ::std::default::Default for Zones0rtt {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl Zones0rtt {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Zones0rttId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::Zones0rttValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<Zones0rtt> for super::Zones0rtt {
            type Error = super::error::ConversionError;
            fn try_from(
                value: Zones0rtt,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::Zones0rtt> for Zones0rtt {
            fn from(value: super::Zones0rtt) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum Zones0rttId {
        #[serde(rename = "0rtt")]
        X0rtt,
    }

    impl ::std::fmt::Display for Zones0rttId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::X0rtt => f.write_str("0rtt"),
            }
        }
    }

    impl ::std::str::FromStr for Zones0rttId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "0rtt" => Ok(Self::X0rtt),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for Zones0rttId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for Zones0rttId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for Zones0rttId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The set of actions to perform if the targets of this rule match the
    ///request. Actions can redirect to another URL or override settings, but
    ///not both.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The set of actions to perform if the targets of this
    /// rule match the\nrequest. Actions can redirect to another URL or override
    /// settings, but\nnot both.\n",
    ///  "examples": [
    ///    [
    ///      {
    ///        "id": "browser_check",
    ///        "value": "on"
    ///      }
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "oneOf": [
    ///      {
    ///        "$ref": "#/components/schemas/zones_always_use_https"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_automatic_https_rewrites"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_browser_cache_ttl"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_browser_check"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_bypass_cache_on_cookie"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_cache_by_device_type"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_cache_deception_armor"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_cache_key_fields"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_cache_level"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_cache_on_cookie"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_cache_ttl_by_status"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_disable_apps"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_disable_performance"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_disable_security"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_disable_zaraz"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_edge_cache_ttl"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_email_obfuscation"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_explicit_cache_control"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_forwarding_url"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_host_header_override"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_ip_geolocation"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_mirage"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_opportunistic_encryption"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_origin_error_page_pass_thru"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_polish"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_resolve_override"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_respect_strong_etag"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_response_buffering"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_rocket_loader"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_security_level"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_sort_query_string_for_cache"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_ssl"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_true_client_ip_header"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_waf"
    ///      }
    ///    ]
    ///  },
    ///  "x-stainless-skip": [
    ///    "terraform"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesActions(pub ::std::vec::Vec<ZonesActionsItem>);

    impl ::std::ops::Deref for ZonesActions {
        type Target = ::std::vec::Vec<ZonesActionsItem>;
        fn deref(&self) -> &::std::vec::Vec<ZonesActionsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesActions> for ::std::vec::Vec<ZonesActionsItem> {
        fn from(value: ZonesActions) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ZonesActionsItem>> for ZonesActions {
        fn from(value: ::std::vec::Vec<ZonesActionsItem>) -> Self {
            Self(value)
        }
    }

    ///`ZonesActionsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/zones_always_use_https"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_automatic_https_rewrites"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_browser_cache_ttl"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_browser_check"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_bypass_cache_on_cookie"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_cache_by_device_type"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_cache_deception_armor"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_cache_key_fields"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_cache_level"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_cache_on_cookie"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_cache_ttl_by_status"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_disable_apps"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_disable_performance"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_disable_security"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_disable_zaraz"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_edge_cache_ttl"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_email_obfuscation"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_explicit_cache_control"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_forwarding_url"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_host_header_override"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_ip_geolocation"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_mirage"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_opportunistic_encryption"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_origin_error_page_pass_thru"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_polish"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_resolve_override"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_respect_strong_etag"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_response_buffering"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_rocket_loader"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_security_level"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_sort_query_string_for_cache"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_ssl"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_true_client_ip_header"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_waf"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ZonesActionsItem {
        AlwaysUseHttps(ZonesAlwaysUseHttps),
        AutomaticHttpsRewrites(ZonesAutomaticHttpsRewrites),
        BrowserCacheTtl(ZonesBrowserCacheTtl),
        BrowserCheck(ZonesBrowserCheck),
        BypassCacheOnCookie(ZonesBypassCacheOnCookie),
        CacheByDeviceType(ZonesCacheByDeviceType),
        CacheDeceptionArmor(ZonesCacheDeceptionArmor),
        CacheKeyFields(ZonesCacheKeyFields),
        CacheLevel(ZonesCacheLevel),
        CacheOnCookie(ZonesCacheOnCookie),
        CacheTtlByStatus(ZonesCacheTtlByStatus),
        DisableApps(ZonesDisableApps),
        DisablePerformance(ZonesDisablePerformance),
        DisableSecurity(ZonesDisableSecurity),
        DisableZaraz(ZonesDisableZaraz),
        EdgeCacheTtl(ZonesEdgeCacheTtl),
        EmailObfuscation(ZonesEmailObfuscation),
        ExplicitCacheControl(ZonesExplicitCacheControl),
        ForwardingUrl(ZonesForwardingUrl),
        HostHeaderOverride(ZonesHostHeaderOverride),
        IpGeolocation(ZonesIpGeolocation),
        Mirage(ZonesMirage),
        OpportunisticEncryption(ZonesOpportunisticEncryption),
        OriginErrorPagePassThru(ZonesOriginErrorPagePassThru),
        Polish(ZonesPolish),
        ResolveOverride(ZonesResolveOverride),
        RespectStrongEtag(ZonesRespectStrongEtag),
        ResponseBuffering(ZonesResponseBuffering),
        RocketLoader(ZonesRocketLoader),
        SecurityLevel(ZonesSecurityLevel),
        SortQueryStringForCache(ZonesSortQueryStringForCache),
        Ssl(ZonesSsl),
        TrueClientIpHeader(ZonesTrueClientIpHeader),
        Waf(ZonesWaf),
    }

    impl ::std::convert::From<ZonesAlwaysUseHttps> for ZonesActionsItem {
        fn from(value: ZonesAlwaysUseHttps) -> Self {
            Self::AlwaysUseHttps(value)
        }
    }

    impl ::std::convert::From<ZonesAutomaticHttpsRewrites> for ZonesActionsItem {
        fn from(value: ZonesAutomaticHttpsRewrites) -> Self {
            Self::AutomaticHttpsRewrites(value)
        }
    }

    impl ::std::convert::From<ZonesBrowserCacheTtl> for ZonesActionsItem {
        fn from(value: ZonesBrowserCacheTtl) -> Self {
            Self::BrowserCacheTtl(value)
        }
    }

    impl ::std::convert::From<ZonesBrowserCheck> for ZonesActionsItem {
        fn from(value: ZonesBrowserCheck) -> Self {
            Self::BrowserCheck(value)
        }
    }

    impl ::std::convert::From<ZonesBypassCacheOnCookie> for ZonesActionsItem {
        fn from(value: ZonesBypassCacheOnCookie) -> Self {
            Self::BypassCacheOnCookie(value)
        }
    }

    impl ::std::convert::From<ZonesCacheByDeviceType> for ZonesActionsItem {
        fn from(value: ZonesCacheByDeviceType) -> Self {
            Self::CacheByDeviceType(value)
        }
    }

    impl ::std::convert::From<ZonesCacheDeceptionArmor> for ZonesActionsItem {
        fn from(value: ZonesCacheDeceptionArmor) -> Self {
            Self::CacheDeceptionArmor(value)
        }
    }

    impl ::std::convert::From<ZonesCacheKeyFields> for ZonesActionsItem {
        fn from(value: ZonesCacheKeyFields) -> Self {
            Self::CacheKeyFields(value)
        }
    }

    impl ::std::convert::From<ZonesCacheLevel> for ZonesActionsItem {
        fn from(value: ZonesCacheLevel) -> Self {
            Self::CacheLevel(value)
        }
    }

    impl ::std::convert::From<ZonesCacheOnCookie> for ZonesActionsItem {
        fn from(value: ZonesCacheOnCookie) -> Self {
            Self::CacheOnCookie(value)
        }
    }

    impl ::std::convert::From<ZonesCacheTtlByStatus> for ZonesActionsItem {
        fn from(value: ZonesCacheTtlByStatus) -> Self {
            Self::CacheTtlByStatus(value)
        }
    }

    impl ::std::convert::From<ZonesDisableApps> for ZonesActionsItem {
        fn from(value: ZonesDisableApps) -> Self {
            Self::DisableApps(value)
        }
    }

    impl ::std::convert::From<ZonesDisablePerformance> for ZonesActionsItem {
        fn from(value: ZonesDisablePerformance) -> Self {
            Self::DisablePerformance(value)
        }
    }

    impl ::std::convert::From<ZonesDisableSecurity> for ZonesActionsItem {
        fn from(value: ZonesDisableSecurity) -> Self {
            Self::DisableSecurity(value)
        }
    }

    impl ::std::convert::From<ZonesDisableZaraz> for ZonesActionsItem {
        fn from(value: ZonesDisableZaraz) -> Self {
            Self::DisableZaraz(value)
        }
    }

    impl ::std::convert::From<ZonesEdgeCacheTtl> for ZonesActionsItem {
        fn from(value: ZonesEdgeCacheTtl) -> Self {
            Self::EdgeCacheTtl(value)
        }
    }

    impl ::std::convert::From<ZonesEmailObfuscation> for ZonesActionsItem {
        fn from(value: ZonesEmailObfuscation) -> Self {
            Self::EmailObfuscation(value)
        }
    }

    impl ::std::convert::From<ZonesExplicitCacheControl> for ZonesActionsItem {
        fn from(value: ZonesExplicitCacheControl) -> Self {
            Self::ExplicitCacheControl(value)
        }
    }

    impl ::std::convert::From<ZonesForwardingUrl> for ZonesActionsItem {
        fn from(value: ZonesForwardingUrl) -> Self {
            Self::ForwardingUrl(value)
        }
    }

    impl ::std::convert::From<ZonesHostHeaderOverride> for ZonesActionsItem {
        fn from(value: ZonesHostHeaderOverride) -> Self {
            Self::HostHeaderOverride(value)
        }
    }

    impl ::std::convert::From<ZonesIpGeolocation> for ZonesActionsItem {
        fn from(value: ZonesIpGeolocation) -> Self {
            Self::IpGeolocation(value)
        }
    }

    impl ::std::convert::From<ZonesMirage> for ZonesActionsItem {
        fn from(value: ZonesMirage) -> Self {
            Self::Mirage(value)
        }
    }

    impl ::std::convert::From<ZonesOpportunisticEncryption> for ZonesActionsItem {
        fn from(value: ZonesOpportunisticEncryption) -> Self {
            Self::OpportunisticEncryption(value)
        }
    }

    impl ::std::convert::From<ZonesOriginErrorPagePassThru> for ZonesActionsItem {
        fn from(value: ZonesOriginErrorPagePassThru) -> Self {
            Self::OriginErrorPagePassThru(value)
        }
    }

    impl ::std::convert::From<ZonesPolish> for ZonesActionsItem {
        fn from(value: ZonesPolish) -> Self {
            Self::Polish(value)
        }
    }

    impl ::std::convert::From<ZonesResolveOverride> for ZonesActionsItem {
        fn from(value: ZonesResolveOverride) -> Self {
            Self::ResolveOverride(value)
        }
    }

    impl ::std::convert::From<ZonesRespectStrongEtag> for ZonesActionsItem {
        fn from(value: ZonesRespectStrongEtag) -> Self {
            Self::RespectStrongEtag(value)
        }
    }

    impl ::std::convert::From<ZonesResponseBuffering> for ZonesActionsItem {
        fn from(value: ZonesResponseBuffering) -> Self {
            Self::ResponseBuffering(value)
        }
    }

    impl ::std::convert::From<ZonesRocketLoader> for ZonesActionsItem {
        fn from(value: ZonesRocketLoader) -> Self {
            Self::RocketLoader(value)
        }
    }

    impl ::std::convert::From<ZonesSecurityLevel> for ZonesActionsItem {
        fn from(value: ZonesSecurityLevel) -> Self {
            Self::SecurityLevel(value)
        }
    }

    impl ::std::convert::From<ZonesSortQueryStringForCache> for ZonesActionsItem {
        fn from(value: ZonesSortQueryStringForCache) -> Self {
            Self::SortQueryStringForCache(value)
        }
    }

    impl ::std::convert::From<ZonesSsl> for ZonesActionsItem {
        fn from(value: ZonesSsl) -> Self {
            Self::Ssl(value)
        }
    }

    impl ::std::convert::From<ZonesTrueClientIpHeader> for ZonesActionsItem {
        fn from(value: ZonesTrueClientIpHeader) -> Self {
            Self::TrueClientIpHeader(value)
        }
    }

    impl ::std::convert::From<ZonesWaf> for ZonesActionsItem {
        fn from(value: ZonesWaf) -> Self {
            Self::Waf(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesAdvancedDdos {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesAdvancedDdosId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesAdvancedDdosValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesAdvancedDdos {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesAdvancedDdos {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesAdvancedDdosId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesAdvancedDdosValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesAdvancedDdos> for super::ZonesAdvancedDdos {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesAdvancedDdos,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesAdvancedDdos> for ZonesAdvancedDdos {
            fn from(value: super::ZonesAdvancedDdos) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesAdvancedDdosId {
        #[serde(rename = "advanced_ddos")]
        AdvancedDdos,
    }

    impl ::std::fmt::Display for ZonesAdvancedDdosId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::AdvancedDdos => f.write_str("advanced_ddos"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesAdvancedDdosId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "advanced_ddos" => Ok(Self::AdvancedDdos),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesAdvancedDdosId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesAdvancedDdosId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesAdvancedDdosId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesAlwaysOnline {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesAlwaysOnlineId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesAlwaysOnlineValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesAlwaysOnline {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesAlwaysOnline {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesAlwaysOnlineId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesAlwaysOnlineValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesAlwaysOnline> for super::ZonesAlwaysOnline {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesAlwaysOnline,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesAlwaysOnline> for ZonesAlwaysOnline {
            fn from(value: super::ZonesAlwaysOnline) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesAlwaysOnlineId {
        #[serde(rename = "always_online")]
        AlwaysOnline,
    }

    impl ::std::fmt::Display for ZonesAlwaysOnlineId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::AlwaysOnline => f.write_str("always_online"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesAlwaysOnlineId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "always_online" => Ok(Self::AlwaysOnline),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesAlwaysOnlineId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesAlwaysOnlineId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesAlwaysOnlineId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesAlwaysUseHttps {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesAlwaysUseHttpsId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesAlwaysUseHttps {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl ZonesAlwaysUseHttps {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesAlwaysUseHttpsId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesAlwaysUseHttps> for super::ZonesAlwaysUseHttps {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesAlwaysUseHttps,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::ZonesAlwaysUseHttps> for ZonesAlwaysUseHttps {
            fn from(value: super::ZonesAlwaysUseHttps) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesAlwaysUseHttpsId {
        #[serde(rename = "always_use_https")]
        AlwaysUseHttps,
    }

    impl ::std::fmt::Display for ZonesAlwaysUseHttpsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::AlwaysUseHttps => f.write_str("always_use_https"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesAlwaysUseHttpsId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "always_use_https" => Ok(Self::AlwaysUseHttps),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesAlwaysUseHttpsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesAlwaysUseHttpsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesAlwaysUseHttpsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesApiResponseCommon {
            errors: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesApiResponseCommon> for super::ZonesApiResponseCommon {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesApiResponseCommon> for ZonesApiResponseCommon {
            fn from(value: super::ZonesApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::ZonesApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZonesApiResponseCommonFailureErrorsItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesApiResponseCommonFailure>
            for super::ZonesApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesApiResponseCommonFailure> for ZonesApiResponseCommonFailure {
            fn from(value: super::ZonesApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl ZonesApiResponseCommonFailureErrorsItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesApiResponseCommonFailureErrorsItem>
            for super::ZonesApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesApiResponseCommonFailureErrorsItem>
            for ZonesApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::ZonesApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///`ZonesApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesApiResponseSingle(pub ZonesSchemasApiResponseCommon);

    impl ::std::ops::Deref for ZonesApiResponseSingle {
        type Target = ZonesSchemasApiResponseCommon;
        fn deref(&self) -> &ZonesSchemasApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesApiResponseSingle> for ZonesSchemasApiResponseCommon {
        fn from(value: ZonesApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<ZonesSchemasApiResponseCommon> for ZonesApiResponseSingle {
        fn from(value: ZonesSchemasApiResponseCommon) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesApiResponseSingleId {
            errors: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZonesApiResponseSingleIdResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesApiResponseSingleId {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesApiResponseSingleId {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesApiResponseSingleIdResult>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesApiResponseSingleId> for super::ZonesApiResponseSingleId {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesApiResponseSingleId,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesApiResponseSingleId> for ZonesApiResponseSingleId {
            fn from(value: super::ZonesApiResponseSingleId) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesApiResponseSingleIdResult {
            id: ::std::result::Result<super::ZonesIdentifier, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesApiResponseSingleIdResult {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl ZonesApiResponseSingleIdResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesApiResponseSingleIdResult>
            for super::ZonesApiResponseSingleIdResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesApiResponseSingleIdResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::ZonesApiResponseSingleIdResult>
            for ZonesApiResponseSingleIdResult
        {
            fn from(value: super::ZonesApiResponseSingleIdResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesAutomaticHttpsRewrites {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesAutomaticHttpsRewritesId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesAutomaticHttpsRewritesValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesAutomaticHttpsRewrites {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesAutomaticHttpsRewrites {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesAutomaticHttpsRewritesId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesAutomaticHttpsRewritesValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesAutomaticHttpsRewrites> for super::ZonesAutomaticHttpsRewrites {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesAutomaticHttpsRewrites,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesAutomaticHttpsRewrites> for ZonesAutomaticHttpsRewrites {
            fn from(value: super::ZonesAutomaticHttpsRewrites) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesAutomaticHttpsRewritesId {
        #[serde(rename = "automatic_https_rewrites")]
        AutomaticHttpsRewrites,
    }

    impl ::std::fmt::Display for ZonesAutomaticHttpsRewritesId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::AutomaticHttpsRewrites => f.write_str("automatic_https_rewrites"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesAutomaticHttpsRewritesId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "automatic_https_rewrites" => Ok(Self::AutomaticHttpsRewrites),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesAutomaticHttpsRewritesId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesAutomaticHttpsRewritesId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesAutomaticHttpsRewritesId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesAutomaticPlatformOptimization {
            cache_by_device_type: ::std::result::Result<bool, ::std::string::String>,
            cf: ::std::result::Result<bool, ::std::string::String>,
            enabled: ::std::result::Result<bool, ::std::string::String>,
            hostnames: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            wordpress: ::std::result::Result<bool, ::std::string::String>,
            wp_plugin: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesAutomaticPlatformOptimization {
            fn default() -> Self {
                Self {
                    cache_by_device_type: Err(
                        "no value supplied for cache_by_device_type".to_string()
                    ),
                    cf: Err("no value supplied for cf".to_string()),
                    enabled: Err("no value supplied for enabled".to_string()),
                    hostnames: Err("no value supplied for hostnames".to_string()),
                    wordpress: Err("no value supplied for wordpress".to_string()),
                    wp_plugin: Err("no value supplied for wp_plugin".to_string()),
                }
            }
        }

        impl ZonesAutomaticPlatformOptimization {
            pub fn cache_by_device_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.cache_by_device_type = value.try_into().map_err(|e| {
                    format!("error converting supplied value for cache_by_device_type: {e}")
                });
                self
            }
            pub fn cf<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.cf = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cf: {e}"));
                self
            }
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn hostnames<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.hostnames = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for hostnames: {e}"));
                self
            }
            pub fn wordpress<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.wordpress = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for wordpress: {e}"));
                self
            }
            pub fn wp_plugin<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.wp_plugin = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for wp_plugin: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesAutomaticPlatformOptimization>
            for super::ZonesAutomaticPlatformOptimization
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesAutomaticPlatformOptimization,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cache_by_device_type: value.cache_by_device_type?,
                    cf: value.cf?,
                    enabled: value.enabled?,
                    hostnames: value.hostnames?,
                    wordpress: value.wordpress?,
                    wp_plugin: value.wp_plugin?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesAutomaticPlatformOptimization>
            for ZonesAutomaticPlatformOptimization
        {
            fn from(value: super::ZonesAutomaticPlatformOptimization) -> Self {
                Self {
                    cache_by_device_type: Ok(value.cache_by_device_type),
                    cf: Ok(value.cf),
                    enabled: Ok(value.enabled),
                    hostnames: Ok(value.hostnames),
                    wordpress: Ok(value.wordpress),
                    wp_plugin: Ok(value.wp_plugin),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesBase {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesBase {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesBase {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesBase> for super::ZonesBase {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesBase,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesBase> for ZonesBase {
            fn from(value: super::ZonesBase) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesBrotli {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesBrotliId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesBrotliValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesBrotli {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesBrotli {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesBrotliId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesBrotliValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesBrotli> for super::ZonesBrotli {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesBrotli,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesBrotli> for ZonesBrotli {
            fn from(value: super::ZonesBrotli) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesBrotliId {
        #[serde(rename = "brotli")]
        Brotli,
    }

    impl ::std::fmt::Display for ZonesBrotliId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Brotli => f.write_str("brotli"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesBrotliId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "brotli" => Ok(Self::Brotli),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesBrotliId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesBrotliId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesBrotliId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesBrowserCacheTtl {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesBrowserCacheTtlId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesBrowserCacheTtl {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesBrowserCacheTtl {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesBrowserCacheTtlId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesBrowserCacheTtl> for super::ZonesBrowserCacheTtl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesBrowserCacheTtl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesBrowserCacheTtl> for ZonesBrowserCacheTtl {
            fn from(value: super::ZonesBrowserCacheTtl) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesBrowserCacheTtlId {
        #[serde(rename = "browser_cache_ttl")]
        BrowserCacheTtl,
    }

    impl ::std::fmt::Display for ZonesBrowserCacheTtlId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::BrowserCacheTtl => f.write_str("browser_cache_ttl"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesBrowserCacheTtlId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "browser_cache_ttl" => Ok(Self::BrowserCacheTtl),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesBrowserCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesBrowserCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesBrowserCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Value of the zone setting in seconds.
    ///Minimum values by plan:
    /// - Free: 1 second
    /// - Pro: 1 second
    /// - Business: 1 second
    /// - Enterprise: 1 second
    ///Setting a TTL of 0 is equivalent to selecting `Respect Existing Headers`
    /// and is allowed for all plans.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Value of the zone setting in seconds.\nMinimum values
    /// by plan:\n- Free: 1 second\n- Pro: 1 second\n- Business: 1 second\n-
    /// Enterprise: 1 second\nSetting a TTL of 0 is equivalent to selecting
    /// `Respect Existing Headers` and is allowed for all plans.",
    ///  "type": "integer",
    ///  "maximum": 31536000.0,
    ///  "minimum": 0.0
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesBrowserCacheTtlValue(pub i64);

    impl ::std::ops::Deref for ZonesBrowserCacheTtlValue {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesBrowserCacheTtlValue> for i64 {
        fn from(value: ZonesBrowserCacheTtlValue) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ZonesBrowserCacheTtlValue {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZonesBrowserCacheTtlValue {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesBrowserCacheTtlValue {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZonesBrowserCacheTtlValue {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesBrowserCacheTtlValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesBrowserCheck {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesBrowserCheckId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesBrowserCheckValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesBrowserCheck {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesBrowserCheck {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesBrowserCheckId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesBrowserCheckValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesBrowserCheck> for super::ZonesBrowserCheck {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesBrowserCheck,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesBrowserCheck> for ZonesBrowserCheck {
            fn from(value: super::ZonesBrowserCheck) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesBrowserCheckId {
        #[serde(rename = "browser_check")]
        BrowserCheck,
    }

    impl ::std::fmt::Display for ZonesBrowserCheckId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::BrowserCheck => f.write_str("browser_check"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesBrowserCheckId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "browser_check" => Ok(Self::BrowserCheck),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesBrowserCheckId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesBrowserCheckId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesBrowserCheckId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesBypassCacheOnCookie {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesBypassCacheOnCookieId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesBypassCacheOnCookieValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesBypassCacheOnCookie {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesBypassCacheOnCookie {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesBypassCacheOnCookieId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesBypassCacheOnCookieValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesBypassCacheOnCookie> for super::ZonesBypassCacheOnCookie {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesBypassCacheOnCookie,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesBypassCacheOnCookie> for ZonesBypassCacheOnCookie {
            fn from(value: super::ZonesBypassCacheOnCookie) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesBypassCacheOnCookieId {
        #[serde(rename = "bypass_cache_on_cookie")]
        BypassCacheOnCookie,
    }

    impl ::std::fmt::Display for ZonesBypassCacheOnCookieId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::BypassCacheOnCookie => f.write_str("bypass_cache_on_cookie"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesBypassCacheOnCookieId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "bypass_cache_on_cookie" => Ok(Self::BypassCacheOnCookie),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesBypassCacheOnCookieId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesBypassCacheOnCookieId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesBypassCacheOnCookieId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The regular expression to use for matching cookie names in the
    ///request. Refer to [Bypass Cache on Cookie
    ///setting](https://developers.cloudflare.com/rules/page-rules/reference/additional-reference/#bypass-cache-on-cookie-setting)
    ///to learn about limited regular expression support.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The regular expression to use for matching cookie names in the\nrequest. Refer to [Bypass Cache on Cookie\nsetting](https://developers.cloudflare.com/rules/page-rules/reference/additional-reference/#bypass-cache-on-cookie-setting)\nto learn about limited regular expression support.\n",
    ///  "examples": [
    ///    "bypass=.*|PHPSESSID=.*"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 150,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesBypassCacheOnCookieValue(::std::string::String);

    impl ::std::ops::Deref for ZonesBypassCacheOnCookieValue {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesBypassCacheOnCookieValue> for ::std::string::String {
        fn from(value: ZonesBypassCacheOnCookieValue) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesBypassCacheOnCookieValue {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() > 150usize {
                return Err("longer than 150 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesBypassCacheOnCookieValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesBypassCacheOnCookieValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesBypassCacheOnCookieValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesBypassCacheOnCookieValue {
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

        #[derive(Clone, Debug)]
        pub struct ZonesCacheByDeviceType {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheByDeviceTypeId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheByDeviceTypeValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheByDeviceType {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheByDeviceType {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheByDeviceTypeId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheByDeviceTypeValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheByDeviceType> for super::ZonesCacheByDeviceType {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheByDeviceType,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheByDeviceType> for ZonesCacheByDeviceType {
            fn from(value: super::ZonesCacheByDeviceType) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCacheByDeviceTypeId {
        #[serde(rename = "cache_by_device_type")]
        CacheByDeviceType,
    }

    impl ::std::fmt::Display for ZonesCacheByDeviceTypeId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CacheByDeviceType => f.write_str("cache_by_device_type"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCacheByDeviceTypeId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "cache_by_device_type" => Ok(Self::CacheByDeviceType),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheByDeviceTypeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheByDeviceTypeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheByDeviceTypeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheDeceptionArmor {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheDeceptionArmorId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheDeceptionArmorValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheDeceptionArmor {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheDeceptionArmor {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheDeceptionArmorId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheDeceptionArmorValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheDeceptionArmor> for super::ZonesCacheDeceptionArmor {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheDeceptionArmor,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheDeceptionArmor> for ZonesCacheDeceptionArmor {
            fn from(value: super::ZonesCacheDeceptionArmor) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCacheDeceptionArmorId {
        #[serde(rename = "cache_deception_armor")]
        CacheDeceptionArmor,
    }

    impl ::std::fmt::Display for ZonesCacheDeceptionArmorId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CacheDeceptionArmor => f.write_str("cache_deception_armor"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCacheDeceptionArmorId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "cache_deception_armor" => Ok(Self::CacheDeceptionArmor),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheDeceptionArmorId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheDeceptionArmorId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheDeceptionArmorId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheKeyFields {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheKeyFieldsId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheKeyFieldsValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheKeyFields {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheKeyFields {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheKeyFieldsId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheKeyFieldsValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheKeyFields> for super::ZonesCacheKeyFields {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheKeyFields,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheKeyFields> for ZonesCacheKeyFields {
            fn from(value: super::ZonesCacheKeyFields) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCacheKeyFieldsId {
        #[serde(rename = "cache_key_fields")]
        CacheKeyFields,
    }

    impl ::std::fmt::Display for ZonesCacheKeyFieldsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CacheKeyFields => f.write_str("cache_key_fields"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCacheKeyFieldsId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "cache_key_fields" => Ok(Self::CacheKeyFields),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheKeyFieldsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheKeyFieldsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheKeyFieldsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheKeyFieldsValue {
            cookie: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheKeyFieldsValueCookie>,
                ::std::string::String,
            >,
            header: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheKeyFieldsValueHeader>,
                ::std::string::String,
            >,
            host: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheKeyFieldsValueHost>,
                ::std::string::String,
            >,
            query_string: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheKeyFieldsValueQueryString>,
                ::std::string::String,
            >,
            user: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheKeyFieldsValueUser>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheKeyFieldsValue {
            fn default() -> Self {
                Self {
                    cookie: Ok(Default::default()),
                    header: Ok(Default::default()),
                    host: Ok(Default::default()),
                    query_string: Ok(Default::default()),
                    user: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheKeyFieldsValue {
            pub fn cookie<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheKeyFieldsValueCookie>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.cookie = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cookie: {e}"));
                self
            }
            pub fn header<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheKeyFieldsValueHeader>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.header = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for header: {e}"));
                self
            }
            pub fn host<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheKeyFieldsValueHost>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.host = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for host: {e}"));
                self
            }
            pub fn query_string<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheKeyFieldsValueQueryString>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.query_string = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for query_string: {e}"));
                self
            }
            pub fn user<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheKeyFieldsValueUser>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.user = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for user: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheKeyFieldsValue> for super::ZonesCacheKeyFieldsValue {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheKeyFieldsValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cookie: value.cookie?,
                    header: value.header?,
                    host: value.host?,
                    query_string: value.query_string?,
                    user: value.user?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheKeyFieldsValue> for ZonesCacheKeyFieldsValue {
            fn from(value: super::ZonesCacheKeyFieldsValue) -> Self {
                Self {
                    cookie: Ok(value.cookie),
                    header: Ok(value.header),
                    host: Ok(value.host),
                    query_string: Ok(value.query_string),
                    user: Ok(value.user),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheKeyFieldsValueCookie {
            check_presence: ::std::result::Result<
                ::std::vec::Vec<super::ZonesCacheKeyFieldsValueCookieCheckPresenceItem>,
                ::std::string::String,
            >,
            include: ::std::result::Result<
                ::std::vec::Vec<super::ZonesCacheKeyFieldsValueCookieIncludeItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheKeyFieldsValueCookie {
            fn default() -> Self {
                Self {
                    check_presence: Ok(Default::default()),
                    include: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheKeyFieldsValueCookie {
            pub fn check_presence<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZonesCacheKeyFieldsValueCookieCheckPresenceItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.check_presence = value.try_into().map_err(|e| {
                    format!("error converting supplied value for check_presence: {e}")
                });
                self
            }
            pub fn include<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZonesCacheKeyFieldsValueCookieIncludeItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.include = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for include: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheKeyFieldsValueCookie>
            for super::ZonesCacheKeyFieldsValueCookie
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheKeyFieldsValueCookie,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    check_presence: value.check_presence?,
                    include: value.include?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheKeyFieldsValueCookie>
            for ZonesCacheKeyFieldsValueCookie
        {
            fn from(value: super::ZonesCacheKeyFieldsValueCookie) -> Self {
                Self {
                    check_presence: Ok(value.check_presence),
                    include: Ok(value.include),
                }
            }
        }

    ///`ZonesCacheKeyFieldsValueCookieCheckPresenceItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "foo"
    ///  ],
    ///  "type": "string",
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesCacheKeyFieldsValueCookieCheckPresenceItem(::std::string::String);

    impl ::std::ops::Deref for ZonesCacheKeyFieldsValueCookieCheckPresenceItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCacheKeyFieldsValueCookieCheckPresenceItem>
        for ::std::string::String
    {
        fn from(value: ZonesCacheKeyFieldsValueCookieCheckPresenceItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesCacheKeyFieldsValueCookieCheckPresenceItem {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheKeyFieldsValueCookieCheckPresenceItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesCacheKeyFieldsValueCookieCheckPresenceItem {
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

    ///`ZonesCacheKeyFieldsValueCookieIncludeItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "foo"
    ///  ],
    ///  "type": "string",
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesCacheKeyFieldsValueCookieIncludeItem(::std::string::String);

    impl ::std::ops::Deref for ZonesCacheKeyFieldsValueCookieIncludeItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCacheKeyFieldsValueCookieIncludeItem> for ::std::string::String {
        fn from(value: ZonesCacheKeyFieldsValueCookieIncludeItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesCacheKeyFieldsValueCookieIncludeItem {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheKeyFieldsValueCookieIncludeItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheKeyFieldsValueCookieIncludeItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheKeyFieldsValueCookieIncludeItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesCacheKeyFieldsValueCookieIncludeItem {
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

        #[derive(Clone, Debug)]
        pub struct ZonesCacheKeyFieldsValueHeader {
            check_presence: ::std::result::Result<
                ::std::vec::Vec<super::ZonesCacheKeyFieldsValueHeaderCheckPresenceItem>,
                ::std::string::String,
            >,
            exclude: ::std::result::Result<
                ::std::vec::Vec<super::ZonesCacheKeyFieldsValueHeaderExcludeItem>,
                ::std::string::String,
            >,
            include: ::std::result::Result<
                ::std::vec::Vec<super::ZonesCacheKeyFieldsValueHeaderIncludeItem>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheKeyFieldsValueHeader {
            fn default() -> Self {
                Self {
                    check_presence: Ok(Default::default()),
                    exclude: Ok(Default::default()),
                    include: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheKeyFieldsValueHeader {
            pub fn check_presence<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZonesCacheKeyFieldsValueHeaderCheckPresenceItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.check_presence = value.try_into().map_err(|e| {
                    format!("error converting supplied value for check_presence: {e}")
                });
                self
            }
            pub fn exclude<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZonesCacheKeyFieldsValueHeaderExcludeItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.exclude = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for exclude: {e}"));
                self
            }
            pub fn include<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZonesCacheKeyFieldsValueHeaderIncludeItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.include = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for include: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheKeyFieldsValueHeader>
            for super::ZonesCacheKeyFieldsValueHeader
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheKeyFieldsValueHeader,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    check_presence: value.check_presence?,
                    exclude: value.exclude?,
                    include: value.include?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheKeyFieldsValueHeader>
            for ZonesCacheKeyFieldsValueHeader
        {
            fn from(value: super::ZonesCacheKeyFieldsValueHeader) -> Self {
                Self {
                    check_presence: Ok(value.check_presence),
                    exclude: Ok(value.exclude),
                    include: Ok(value.include),
                }
            }
        }

    ///`ZonesCacheKeyFieldsValueHeaderCheckPresenceItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "foo"
    ///  ],
    ///  "type": "string",
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesCacheKeyFieldsValueHeaderCheckPresenceItem(::std::string::String);

    impl ::std::ops::Deref for ZonesCacheKeyFieldsValueHeaderCheckPresenceItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCacheKeyFieldsValueHeaderCheckPresenceItem>
        for ::std::string::String
    {
        fn from(value: ZonesCacheKeyFieldsValueHeaderCheckPresenceItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesCacheKeyFieldsValueHeaderCheckPresenceItem {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheKeyFieldsValueHeaderCheckPresenceItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesCacheKeyFieldsValueHeaderCheckPresenceItem {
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

    ///`ZonesCacheKeyFieldsValueHeaderExcludeItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "foo"
    ///  ],
    ///  "type": "string",
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesCacheKeyFieldsValueHeaderExcludeItem(::std::string::String);

    impl ::std::ops::Deref for ZonesCacheKeyFieldsValueHeaderExcludeItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCacheKeyFieldsValueHeaderExcludeItem> for ::std::string::String {
        fn from(value: ZonesCacheKeyFieldsValueHeaderExcludeItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesCacheKeyFieldsValueHeaderExcludeItem {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheKeyFieldsValueHeaderExcludeItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheKeyFieldsValueHeaderExcludeItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheKeyFieldsValueHeaderExcludeItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesCacheKeyFieldsValueHeaderExcludeItem {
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

    ///`ZonesCacheKeyFieldsValueHeaderIncludeItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "foo"
    ///  ],
    ///  "type": "string",
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesCacheKeyFieldsValueHeaderIncludeItem(::std::string::String);

    impl ::std::ops::Deref for ZonesCacheKeyFieldsValueHeaderIncludeItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCacheKeyFieldsValueHeaderIncludeItem> for ::std::string::String {
        fn from(value: ZonesCacheKeyFieldsValueHeaderIncludeItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesCacheKeyFieldsValueHeaderIncludeItem {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheKeyFieldsValueHeaderIncludeItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheKeyFieldsValueHeaderIncludeItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheKeyFieldsValueHeaderIncludeItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesCacheKeyFieldsValueHeaderIncludeItem {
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

        #[derive(Clone, Debug)]
        pub struct ZonesCacheKeyFieldsValueHost {
            resolved: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesCacheKeyFieldsValueHost {
            fn default() -> Self {
                Self {
                    resolved: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheKeyFieldsValueHost {
            pub fn resolved<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.resolved = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for resolved: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheKeyFieldsValueHost> for super::ZonesCacheKeyFieldsValueHost {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheKeyFieldsValueHost,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    resolved: value.resolved?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheKeyFieldsValueHost> for ZonesCacheKeyFieldsValueHost {
            fn from(value: super::ZonesCacheKeyFieldsValueHost) -> Self {
                Self {
                    resolved: Ok(value.resolved),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheKeyFieldsValueQueryString {
            exclude: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheKeyFieldsValueQueryStringExclude>,
                ::std::string::String,
            >,
            include: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheKeyFieldsValueQueryStringInclude>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheKeyFieldsValueQueryString {
            fn default() -> Self {
                Self {
                    exclude: Ok(Default::default()),
                    include: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheKeyFieldsValueQueryString {
            pub fn exclude<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheKeyFieldsValueQueryStringExclude>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.exclude = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for exclude: {e}"));
                self
            }
            pub fn include<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheKeyFieldsValueQueryStringInclude>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.include = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for include: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheKeyFieldsValueQueryString>
            for super::ZonesCacheKeyFieldsValueQueryString
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheKeyFieldsValueQueryString,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    exclude: value.exclude?,
                    include: value.include?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheKeyFieldsValueQueryString>
            for ZonesCacheKeyFieldsValueQueryString
        {
            fn from(value: super::ZonesCacheKeyFieldsValueQueryString) -> Self {
                Self {
                    exclude: Ok(value.exclude),
                    include: Ok(value.include),
                }
            }
        }

    ///`ZonesCacheKeyFieldsValueQueryStringExclude`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "description": "Ignore all query string parameters.\n",
    ///      "type": "string",
    ///      "enum": [
    ///        "*"
    ///      ]
    ///    },
    ///    {
    ///      "description": "A list of query string parameters to ignore.\n",
    ///      "examples": [
    ///        [
    ///          "foo",
    ///          "bar"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "examples": [
    ///          "foo"
    ///        ],
    ///        "type": "string",
    ///        "minLength": 1
    ///      },
    ///      "maxItems": 50,
    ///      "minItems": 1
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ZonesCacheKeyFieldsValueQueryStringExclude {
        String(ZonesCacheKeyFieldsValueQueryStringExcludeString),
        Array(::std::vec::Vec<ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem>),
    }

    impl ::std::convert::From<::std::vec::Vec<ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem>>
        for ZonesCacheKeyFieldsValueQueryStringExclude
    {
        fn from(
            value: ::std::vec::Vec<ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem>,
        ) -> Self {
            Self::Array(value)
        }
    }

    ///`ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "foo"
    ///  ],
    ///  "type": "string",
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem(::std::string::String);

    impl ::std::ops::Deref for ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem>
        for ::std::string::String
    {
        fn from(value: ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesCacheKeyFieldsValueQueryStringExcludeArrayItem {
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

    ///`ZonesCacheKeyFieldsValueQueryStringInclude`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "description": "Include all query string parameters.\n",
    ///      "type": "string",
    ///      "enum": [
    ///        "*"
    ///      ]
    ///    },
    ///    {
    ///      "description": "A list of query string parameters to include.\n",
    ///      "examples": [
    ///        [
    ///          "foo",
    ///          "bar"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "examples": [
    ///          "foo"
    ///        ],
    ///        "type": "string",
    ///        "minLength": 1
    ///      },
    ///      "maxItems": 50,
    ///      "minItems": 1
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ZonesCacheKeyFieldsValueQueryStringInclude {
        String(ZonesCacheKeyFieldsValueQueryStringIncludeString),
        Array(::std::vec::Vec<ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem>),
    }

    impl ::std::convert::From<::std::vec::Vec<ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem>>
        for ZonesCacheKeyFieldsValueQueryStringInclude
    {
        fn from(
            value: ::std::vec::Vec<ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem>,
        ) -> Self {
            Self::Array(value)
        }
    }

    ///`ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "foo"
    ///  ],
    ///  "type": "string",
    ///  "minLength": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem(::std::string::String);

    impl ::std::ops::Deref for ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem>
        for ::std::string::String
    {
        fn from(value: ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesCacheKeyFieldsValueQueryStringIncludeArrayItem {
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

        #[derive(Clone, Debug)]
        pub struct ZonesCacheKeyFieldsValueUser {
            device_type: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            geo: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            lang: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesCacheKeyFieldsValueUser {
            fn default() -> Self {
                Self {
                    device_type: Ok(Default::default()),
                    geo: Ok(Default::default()),
                    lang: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheKeyFieldsValueUser {
            pub fn device_type<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.device_type = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for device_type: {e}"));
                self
            }
            pub fn geo<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.geo = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for geo: {e}"));
                self
            }
            pub fn lang<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.lang = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for lang: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheKeyFieldsValueUser> for super::ZonesCacheKeyFieldsValueUser {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheKeyFieldsValueUser,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    device_type: value.device_type?,
                    geo: value.geo?,
                    lang: value.lang?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheKeyFieldsValueUser> for ZonesCacheKeyFieldsValueUser {
            fn from(value: super::ZonesCacheKeyFieldsValueUser) -> Self {
                Self {
                    device_type: Ok(value.device_type),
                    geo: Ok(value.geo),
                    lang: Ok(value.lang),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheLevel {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheLevelId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheLevelValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheLevel {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheLevel {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheLevelId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheLevelValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheLevel> for super::ZonesCacheLevel {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheLevel,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheLevel> for ZonesCacheLevel {
            fn from(value: super::ZonesCacheLevel) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCacheLevelId {
        #[serde(rename = "cache_level")]
        CacheLevel,
    }

    impl ::std::fmt::Display for ZonesCacheLevelId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CacheLevel => f.write_str("cache_level"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCacheLevelId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "cache_level" => Ok(Self::CacheLevel),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheOnCookie {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheOnCookieId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheOnCookieValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheOnCookie {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheOnCookie {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheOnCookieId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheOnCookieValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheOnCookie> for super::ZonesCacheOnCookie {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheOnCookie,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheOnCookie> for ZonesCacheOnCookie {
            fn from(value: super::ZonesCacheOnCookie) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCacheOnCookieId {
        #[serde(rename = "cache_on_cookie")]
        CacheOnCookie,
    }

    impl ::std::fmt::Display for ZonesCacheOnCookieId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CacheOnCookie => f.write_str("cache_on_cookie"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCacheOnCookieId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "cache_on_cookie" => Ok(Self::CacheOnCookie),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheOnCookieId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheOnCookieId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheOnCookieId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The regular expression to use for matching cookie names in the
    ///request.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The regular expression to use for matching cookie names
    /// in the\nrequest.\n",
    ///  "examples": [
    ///    "bypass=.*|PHPSESSID=.*"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 150,
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesCacheOnCookieValue(::std::string::String);

    impl ::std::ops::Deref for ZonesCacheOnCookieValue {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCacheOnCookieValue> for ::std::string::String {
        fn from(value: ZonesCacheOnCookieValue) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesCacheOnCookieValue {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() > 150usize {
                return Err("longer than 150 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheOnCookieValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheOnCookieValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheOnCookieValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesCacheOnCookieValue {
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

        #[derive(Clone, Debug)]
        pub struct ZonesCacheRulesAegis {
            id: ::std::result::Result<super::ZonesCacheRulesAegisId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheRulesAegisValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheRulesAegis {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheRulesAegis {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesCacheRulesAegisId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheRulesAegisValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheRulesAegis> for super::ZonesCacheRulesAegis {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheRulesAegis,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheRulesAegis> for ZonesCacheRulesAegis {
            fn from(value: super::ZonesCacheRulesAegis) -> Self {
                Self {
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCacheRulesAegisId {
        #[serde(rename = "aegis")]
        Aegis,
    }

    impl ::std::fmt::Display for ZonesCacheRulesAegisId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Aegis => f.write_str("aegis"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCacheRulesAegisId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "aegis" => Ok(Self::Aegis),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheRulesAegisId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheRulesAegisId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheRulesAegisId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheRulesAegisValue {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            pool_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheRulesAegisValue {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                    pool_id: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheRulesAegisValue {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn pool_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pool_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for pool_id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheRulesAegisValue> for super::ZonesCacheRulesAegisValue {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheRulesAegisValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                    pool_id: value.pool_id?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheRulesAegisValue> for ZonesCacheRulesAegisValue {
            fn from(value: super::ZonesCacheRulesAegisValue) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                    pool_id: Ok(value.pool_id),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheRulesBase {
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheRulesBase {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheRulesBase {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheRulesBase> for super::ZonesCacheRulesBase {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheRulesBase,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    modified_on: value.modified_on?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheRulesBase> for ZonesCacheRulesBase {
            fn from(value: super::ZonesCacheRulesBase) -> Self {
                Self {
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheRulesOriginH2MaxStreams {
            id: ::std::result::Result<
                super::ZonesCacheRulesOriginH2MaxStreamsId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheRulesOriginH2MaxStreamsValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheRulesOriginH2MaxStreams {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheRulesOriginH2MaxStreams {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesCacheRulesOriginH2MaxStreamsId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheRulesOriginH2MaxStreamsValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheRulesOriginH2MaxStreams>
            for super::ZonesCacheRulesOriginH2MaxStreams
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheRulesOriginH2MaxStreams,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheRulesOriginH2MaxStreams>
            for ZonesCacheRulesOriginH2MaxStreams
        {
            fn from(value: super::ZonesCacheRulesOriginH2MaxStreams) -> Self {
                Self {
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCacheRulesOriginH2MaxStreamsId {
        #[serde(rename = "origin_h2_max_streams")]
        OriginH2MaxStreams,
    }

    impl ::std::fmt::Display for ZonesCacheRulesOriginH2MaxStreamsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::OriginH2MaxStreams => f.write_str("origin_h2_max_streams"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCacheRulesOriginH2MaxStreamsId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "origin_h2_max_streams" => Ok(Self::OriginH2MaxStreams),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheRulesOriginH2MaxStreamsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheRulesOriginH2MaxStreamsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheRulesOriginH2MaxStreamsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Value of the Origin H2 Max Streams Setting.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Value of the Origin H2 Max Streams Setting.",
    ///  "examples": [
    ///    50
    ///  ],
    ///  "type": "integer",
    ///  "maximum": 1000.0,
    ///  "minimum": 1.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesCacheRulesOriginH2MaxStreamsValue(pub ::std::num::NonZeroU64);

    impl ::std::ops::Deref for ZonesCacheRulesOriginH2MaxStreamsValue {
        type Target = ::std::num::NonZeroU64;
        fn deref(&self) -> &::std::num::NonZeroU64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCacheRulesOriginH2MaxStreamsValue> for ::std::num::NonZeroU64 {
        fn from(value: ZonesCacheRulesOriginH2MaxStreamsValue) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::num::NonZeroU64> for ZonesCacheRulesOriginH2MaxStreamsValue {
        fn from(value: ::std::num::NonZeroU64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZonesCacheRulesOriginH2MaxStreamsValue {
        type Err = <::std::num::NonZeroU64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheRulesOriginH2MaxStreamsValue {
        type Error = <::std::num::NonZeroU64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZonesCacheRulesOriginH2MaxStreamsValue {
        type Error = <::std::num::NonZeroU64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesCacheRulesOriginH2MaxStreamsValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheRulesOriginMaxHttpVersion {
            id: ::std::result::Result<
                super::ZonesCacheRulesOriginMaxHttpVersionId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheRulesOriginMaxHttpVersionValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheRulesOriginMaxHttpVersion {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheRulesOriginMaxHttpVersion {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesCacheRulesOriginMaxHttpVersionId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheRulesOriginMaxHttpVersionValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheRulesOriginMaxHttpVersion>
            for super::ZonesCacheRulesOriginMaxHttpVersion
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheRulesOriginMaxHttpVersion,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheRulesOriginMaxHttpVersion>
            for ZonesCacheRulesOriginMaxHttpVersion
        {
            fn from(value: super::ZonesCacheRulesOriginMaxHttpVersion) -> Self {
                Self {
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCacheRulesOriginMaxHttpVersionId {
        #[serde(rename = "origin_max_http_version")]
        OriginMaxHttpVersion,
    }

    impl ::std::fmt::Display for ZonesCacheRulesOriginMaxHttpVersionId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::OriginMaxHttpVersion => f.write_str("origin_max_http_version"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCacheRulesOriginMaxHttpVersionId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "origin_max_http_version" => Ok(Self::OriginMaxHttpVersion),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheRulesOriginMaxHttpVersionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheRulesOriginMaxHttpVersionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheRulesOriginMaxHttpVersionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesCacheTtlByStatus {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheTtlByStatusId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::collections::HashMap<
                    ::std::string::String,
                    super::ZonesCacheTtlByStatusValueValue,
                >,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesCacheTtlByStatus {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesCacheTtlByStatus {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheTtlByStatusId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<
                        ::std::string::String,
                        super::ZonesCacheTtlByStatusValueValue,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCacheTtlByStatus> for super::ZonesCacheTtlByStatus {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCacheTtlByStatus,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCacheTtlByStatus> for ZonesCacheTtlByStatus {
            fn from(value: super::ZonesCacheTtlByStatus) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCacheTtlByStatusId {
        #[serde(rename = "cache_ttl_by_status")]
        CacheTtlByStatus,
    }

    impl ::std::fmt::Display for ZonesCacheTtlByStatusId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CacheTtlByStatus => f.write_str("cache_ttl_by_status"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCacheTtlByStatusId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "cache_ttl_by_status" => Ok(Self::CacheTtlByStatus),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheTtlByStatusId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheTtlByStatusId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheTtlByStatusId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`ZonesCacheTtlByStatusValueValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "description": "`no-store` (equivalent to -1), `no-cache`
    /// (equivalent to 0)\n",
    ///      "examples": [
    ///        "no-cache"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "no-cache",
    ///        "no-store"
    ///      ]
    ///    },
    ///    {
    ///      "description": "An integer value that defines the duration an asset
    /// is valid in\nseconds.\n",
    ///      "examples": [
    ///        86400
    ///      ],
    ///      "type": "integer"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ZonesCacheTtlByStatusValueValue {
        String(ZonesCacheTtlByStatusValueValueString),
        Integer(i64),
    }

    impl ::std::str::FromStr for ZonesCacheTtlByStatusValueValue {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if let Ok(v) = value.parse() {
                Ok(Self::String(v))
            } else if let Ok(v) = value.parse() {
                Ok(Self::Integer(v))
            } else {
                Err("string conversion failed for all variants".into())
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCacheTtlByStatusValueValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCacheTtlByStatusValueValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCacheTtlByStatusValueValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesCacheTtlByStatusValueValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Integer(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<i64> for ZonesCacheTtlByStatusValueValue {
        fn from(value: i64) -> Self {
            Self::Integer(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesChallengeTtl {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesChallengeTtlId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesChallengeTtlValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesChallengeTtl {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesChallengeTtl {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesChallengeTtlId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesChallengeTtlValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesChallengeTtl> for super::ZonesChallengeTtl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesChallengeTtl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesChallengeTtl> for ZonesChallengeTtl {
            fn from(value: super::ZonesChallengeTtl) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesChallengeTtlId {
        #[serde(rename = "challenge_ttl")]
        ChallengeTtl,
    }

    impl ::std::fmt::Display for ZonesChallengeTtlId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ChallengeTtl => f.write_str("challenge_ttl"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesChallengeTtlId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "challenge_ttl" => Ok(Self::ChallengeTtl),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesChallengeTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesChallengeTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesChallengeTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`ZonesChallengeTtlValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Value of the zone setting.",
    ///  "type": "number",
    ///  "enum": [
    ///    300.0,
    ///    900.0,
    ///    1800.0,
    ///    2700.0,
    ///    3600.0,
    ///    7200.0,
    ///    10800.0,
    ///    14400.0,
    ///    28800.0,
    ///    57600.0,
    ///    86400.0,
    ///    604800.0,
    ///    2592000.0,
    ///    31536000.0
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesChallengeTtlValue(f64);

    impl ::std::ops::Deref for ZonesChallengeTtlValue {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesChallengeTtlValue> for f64 {
        fn from(value: ZonesChallengeTtlValue) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<f64> for ZonesChallengeTtlValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: f64) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if ![
                300.0_f64,
                900.0_f64,
                1800.0_f64,
                2700.0_f64,
                3600.0_f64,
                7200.0_f64,
                10800.0_f64,
                14400.0_f64,
                28800.0_f64,
                57600.0_f64,
                86400.0_f64,
                604800.0_f64,
                2592000.0_f64,
                31536000.0_f64,
            ]
            .contains(&value)
            {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesChallengeTtlValue {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<f64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesChinaNetworkEnabled {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesChinaNetworkEnabledId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value:
                ::std::result::Result<super::ZonesChinaNetworkEnabledValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesChinaNetworkEnabled {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesChinaNetworkEnabled {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesChinaNetworkEnabledId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesChinaNetworkEnabledValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesChinaNetworkEnabled> for super::ZonesChinaNetworkEnabled {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesChinaNetworkEnabled,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesChinaNetworkEnabled> for ZonesChinaNetworkEnabled {
            fn from(value: super::ZonesChinaNetworkEnabled) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesChinaNetworkEnabledId {
        #[serde(rename = "china_network_enabled")]
        ChinaNetworkEnabled,
    }

    impl ::std::fmt::Display for ZonesChinaNetworkEnabledId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ChinaNetworkEnabled => f.write_str("china_network_enabled"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesChinaNetworkEnabledId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "china_network_enabled" => Ok(Self::ChinaNetworkEnabled),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesChinaNetworkEnabledId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesChinaNetworkEnabledId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesChinaNetworkEnabledId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesCiphers {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesCiphersId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesCiphersValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesCiphers {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesCiphers {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesCiphersId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesCiphersValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCiphers> for super::ZonesCiphers {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCiphers,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCiphers> for ZonesCiphers {
            fn from(value: super::ZonesCiphers) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCiphersId {
        #[serde(rename = "ciphers")]
        Ciphers,
    }

    impl ::std::fmt::Display for ZonesCiphersId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Ciphers => f.write_str("ciphers"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCiphersId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "ciphers" => Ok(Self::Ciphers),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCiphersId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCiphersId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCiphersId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Value of the zone setting.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Value of the zone setting.",
    ///  "examples": [
    ///    [
    ///      "ECDHE-RSA-AES128-GCM-SHA256",
    ///      "AES128-SHA"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string"
    ///  },
    ///  "uniqueItems": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesCiphersValue(pub Vec<::std::string::String>);

    impl ::std::ops::Deref for ZonesCiphersValue {
        type Target = Vec<::std::string::String>;
        fn deref(&self) -> &Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCiphersValue> for Vec<::std::string::String> {
        fn from(value: ZonesCiphersValue) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<Vec<::std::string::String>> for ZonesCiphersValue {
        fn from(value: Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesCnameFlattening {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesCnameFlatteningId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesCnameFlatteningValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesCnameFlattening {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesCnameFlattening {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesCnameFlatteningId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesCnameFlatteningValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesCnameFlattening> for super::ZonesCnameFlattening {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesCnameFlattening,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesCnameFlattening> for ZonesCnameFlattening {
            fn from(value: super::ZonesCnameFlattening) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesCnameFlatteningId {
        #[serde(rename = "cname_flattening")]
        CnameFlattening,
    }

    impl ::std::fmt::Display for ZonesCnameFlatteningId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CnameFlattening => f.write_str("cname_flattening"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesCnameFlatteningId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "cname_flattening" => Ok(Self::CnameFlattening),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCnameFlatteningId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesCnameFlatteningId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesCnameFlatteningId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesComponentsSchemasApiResponseCommon {
            errors: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::ZonesComponentsSchemasApiResponseCommonResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesComponentsSchemasApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesComponentsSchemasApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesComponentsSchemasApiResponseCommonResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesComponentsSchemasApiResponseCommon>
            for super::ZonesComponentsSchemasApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesComponentsSchemasApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesComponentsSchemasApiResponseCommon>
            for ZonesComponentsSchemasApiResponseCommon
        {
            fn from(value: super::ZonesComponentsSchemasApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesComponentsSchemasApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::ZonesComponentsSchemasApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<
                    ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                >,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesComponentsSchemasApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesComponentsSchemasApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<
                        super::ZonesComponentsSchemasApiResponseCommonFailureErrorsItem,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesComponentsSchemasApiResponseCommonFailure>
            for super::ZonesComponentsSchemasApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesComponentsSchemasApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesComponentsSchemasApiResponseCommonFailure>
            for ZonesComponentsSchemasApiResponseCommonFailure
        {
            fn from(value: super::ZonesComponentsSchemasApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesComponentsSchemasApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesComponentsSchemasApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl ZonesComponentsSchemasApiResponseCommonFailureErrorsItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesComponentsSchemasApiResponseCommonFailureErrorsItem>
            for super::ZonesComponentsSchemasApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesComponentsSchemasApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesComponentsSchemasApiResponseCommonFailureErrorsItem>
            for ZonesComponentsSchemasApiResponseCommonFailureErrorsItem
        {
            fn from(
                value: super::ZonesComponentsSchemasApiResponseCommonFailureErrorsItem,
            ) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

    ///`ZonesComponentsSchemasApiResponseCommonResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object"
    ///    },
    ///    {
    ///      "type": "array",
    ///      "items": {}
    ///    },
    ///    {
    ///      "type": "string"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ZonesComponentsSchemasApiResponseCommonResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Value>),
        String(::std::string::String),
    }

        #[derive(Clone, Debug)]
        pub struct ZonesContentConverter {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesContentConverterId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesContentConverterValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesContentConverter {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesContentConverter {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesContentConverterId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesContentConverterValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesContentConverter> for super::ZonesContentConverter {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesContentConverter,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesContentConverter> for ZonesContentConverter {
            fn from(value: super::ZonesContentConverter) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesContentConverterId {
        #[serde(rename = "content_converter")]
        ContentConverter,
    }

    impl ::std::fmt::Display for ZonesContentConverterId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ContentConverter => f.write_str("content_converter"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesContentConverterId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "content_converter" => Ok(Self::ContentConverter),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesContentConverterId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesContentConverterId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesContentConverterId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The timestamp of when the Page Rule was created.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The timestamp of when the Page Rule was created.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2014-01-01T05:20:00.12345Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesCreatedOn(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for ZonesCreatedOn {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesCreatedOn> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: ZonesCreatedOn) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for ZonesCreatedOn {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZonesCreatedOn {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesCreatedOn {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZonesCreatedOn {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesCreatedOn {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesDevelopmentMode {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesDevelopmentModeId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            time_remaining:
                ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            value: ::std::result::Result<super::ZonesDevelopmentModeValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesDevelopmentMode {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    time_remaining: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesDevelopmentMode {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesDevelopmentModeId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn time_remaining<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.time_remaining = value.try_into().map_err(|e| {
                    format!("error converting supplied value for time_remaining: {e}")
                });
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesDevelopmentModeValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesDevelopmentMode> for super::ZonesDevelopmentMode {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesDevelopmentMode,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    time_remaining: value.time_remaining?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesDevelopmentMode> for ZonesDevelopmentMode {
            fn from(value: super::ZonesDevelopmentMode) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    time_remaining: Ok(value.time_remaining),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesDevelopmentModeId {
        #[serde(rename = "development_mode")]
        DevelopmentMode,
    }

    impl ::std::fmt::Display for ZonesDevelopmentModeId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::DevelopmentMode => f.write_str("development_mode"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesDevelopmentModeId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "development_mode" => Ok(Self::DevelopmentMode),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesDevelopmentModeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesDevelopmentModeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesDevelopmentModeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesDisableApps {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesDisableAppsId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesDisableApps {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl ZonesDisableApps {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesDisableAppsId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesDisableApps> for super::ZonesDisableApps {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesDisableApps,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::ZonesDisableApps> for ZonesDisableApps {
            fn from(value: super::ZonesDisableApps) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesDisableAppsId {
        #[serde(rename = "disable_apps")]
        DisableApps,
    }

    impl ::std::fmt::Display for ZonesDisableAppsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::DisableApps => f.write_str("disable_apps"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesDisableAppsId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "disable_apps" => Ok(Self::DisableApps),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesDisableAppsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesDisableAppsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesDisableAppsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesDisablePerformance {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesDisablePerformanceId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesDisablePerformance {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl ZonesDisablePerformance {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesDisablePerformanceId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesDisablePerformance> for super::ZonesDisablePerformance {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesDisablePerformance,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::ZonesDisablePerformance> for ZonesDisablePerformance {
            fn from(value: super::ZonesDisablePerformance) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesDisablePerformanceId {
        #[serde(rename = "disable_performance")]
        DisablePerformance,
    }

    impl ::std::fmt::Display for ZonesDisablePerformanceId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::DisablePerformance => f.write_str("disable_performance"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesDisablePerformanceId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "disable_performance" => Ok(Self::DisablePerformance),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesDisablePerformanceId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesDisablePerformanceId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesDisablePerformanceId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesDisableSecurity {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesDisableSecurityId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesDisableSecurity {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl ZonesDisableSecurity {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesDisableSecurityId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesDisableSecurity> for super::ZonesDisableSecurity {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesDisableSecurity,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::ZonesDisableSecurity> for ZonesDisableSecurity {
            fn from(value: super::ZonesDisableSecurity) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesDisableSecurityId {
        #[serde(rename = "disable_security")]
        DisableSecurity,
    }

    impl ::std::fmt::Display for ZonesDisableSecurityId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::DisableSecurity => f.write_str("disable_security"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesDisableSecurityId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "disable_security" => Ok(Self::DisableSecurity),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesDisableSecurityId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesDisableSecurityId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesDisableSecurityId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesDisableZaraz {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesDisableZarazId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesDisableZaraz {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl ZonesDisableZaraz {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesDisableZarazId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesDisableZaraz> for super::ZonesDisableZaraz {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesDisableZaraz,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::ZonesDisableZaraz> for ZonesDisableZaraz {
            fn from(value: super::ZonesDisableZaraz) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesDisableZarazId {
        #[serde(rename = "disable_zaraz")]
        DisableZaraz,
    }

    impl ::std::fmt::Display for ZonesDisableZarazId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::DisableZaraz => f.write_str("disable_zaraz"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesDisableZarazId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "disable_zaraz" => Ok(Self::DisableZaraz),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesDisableZarazId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesDisableZarazId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesDisableZarazId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesEarlyHints {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesEarlyHintsId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesEarlyHintsValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesEarlyHints {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesEarlyHints {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesEarlyHintsId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesEarlyHintsValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesEarlyHints> for super::ZonesEarlyHints {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesEarlyHints,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesEarlyHints> for ZonesEarlyHints {
            fn from(value: super::ZonesEarlyHints) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesEarlyHintsId {
        #[serde(rename = "early_hints")]
        EarlyHints,
    }

    impl ::std::fmt::Display for ZonesEarlyHintsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::EarlyHints => f.write_str("early_hints"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesEarlyHintsId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "early_hints" => Ok(Self::EarlyHints),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesEarlyHintsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesEarlyHintsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesEarlyHintsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesEdgeCacheTtl {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesEdgeCacheTtlId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<::std::num::NonZeroU64>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesEdgeCacheTtl {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesEdgeCacheTtl {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesEdgeCacheTtlId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::num::NonZeroU64>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesEdgeCacheTtl> for super::ZonesEdgeCacheTtl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesEdgeCacheTtl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesEdgeCacheTtl> for ZonesEdgeCacheTtl {
            fn from(value: super::ZonesEdgeCacheTtl) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesEdgeCacheTtlId {
        #[serde(rename = "edge_cache_ttl")]
        EdgeCacheTtl,
    }

    impl ::std::fmt::Display for ZonesEdgeCacheTtlId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::EdgeCacheTtl => f.write_str("edge_cache_ttl"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesEdgeCacheTtlId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "edge_cache_ttl" => Ok(Self::EdgeCacheTtl),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesEdgeCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesEdgeCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesEdgeCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`ZonesEdgeCacheTtlValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Value of the zone setting.\nNotes: The minimum TTL
    /// available depends on the plan level of the zone. (Enterprise = 30,
    /// Business = 1800, Pro = 3600, Free = 7200)",
    ///  "type": "number",
    ///  "enum": [
    ///    30.0,
    ///    60.0,
    ///    300.0,
    ///    1200.0,
    ///    1800.0,
    ///    3600.0,
    ///    7200.0,
    ///    10800.0,
    ///    14400.0,
    ///    18000.0,
    ///    28800.0,
    ///    43200.0,
    ///    57600.0,
    ///    72000.0,
    ///    86400.0,
    ///    172800.0,
    ///    259200.0,
    ///    345600.0,
    ///    432000.0,
    ///    518400.0,
    ///    604800.0
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesEdgeCacheTtlValue(f64);

    impl ::std::ops::Deref for ZonesEdgeCacheTtlValue {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesEdgeCacheTtlValue> for f64 {
        fn from(value: ZonesEdgeCacheTtlValue) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<f64> for ZonesEdgeCacheTtlValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: f64) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if ![
                30.0_f64,
                60.0_f64,
                300.0_f64,
                1200.0_f64,
                1800.0_f64,
                3600.0_f64,
                7200.0_f64,
                10800.0_f64,
                14400.0_f64,
                18000.0_f64,
                28800.0_f64,
                43200.0_f64,
                57600.0_f64,
                72000.0_f64,
                86400.0_f64,
                172800.0_f64,
                259200.0_f64,
                345600.0_f64,
                432000.0_f64,
                518400.0_f64,
                604800.0_f64,
            ]
            .contains(&value)
            {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesEdgeCacheTtlValue {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<f64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesEmailObfuscation {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesEmailObfuscationId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesEmailObfuscationValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesEmailObfuscation {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesEmailObfuscation {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesEmailObfuscationId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesEmailObfuscationValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesEmailObfuscation> for super::ZonesEmailObfuscation {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesEmailObfuscation,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesEmailObfuscation> for ZonesEmailObfuscation {
            fn from(value: super::ZonesEmailObfuscation) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesEmailObfuscationId {
        #[serde(rename = "email_obfuscation")]
        EmailObfuscation,
    }

    impl ::std::fmt::Display for ZonesEmailObfuscationId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::EmailObfuscation => f.write_str("email_obfuscation"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesEmailObfuscationId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "email_obfuscation" => Ok(Self::EmailObfuscation),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesEmailObfuscationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesEmailObfuscationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesEmailObfuscationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesExplicitCacheControl {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesExplicitCacheControlId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesExplicitCacheControlValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesExplicitCacheControl {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesExplicitCacheControl {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesExplicitCacheControlId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesExplicitCacheControlValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesExplicitCacheControl> for super::ZonesExplicitCacheControl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesExplicitCacheControl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesExplicitCacheControl> for ZonesExplicitCacheControl {
            fn from(value: super::ZonesExplicitCacheControl) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesExplicitCacheControlId {
        #[serde(rename = "explicit_cache_control")]
        ExplicitCacheControl,
    }

    impl ::std::fmt::Display for ZonesExplicitCacheControlId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ExplicitCacheControl => f.write_str("explicit_cache_control"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesExplicitCacheControlId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "explicit_cache_control" => Ok(Self::ExplicitCacheControl),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesExplicitCacheControlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesExplicitCacheControlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesExplicitCacheControlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesForwardingUrl {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesForwardingUrlId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesForwardingUrlValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesForwardingUrl {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesForwardingUrl {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesForwardingUrlId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesForwardingUrlValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesForwardingUrl> for super::ZonesForwardingUrl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesForwardingUrl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesForwardingUrl> for ZonesForwardingUrl {
            fn from(value: super::ZonesForwardingUrl) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesForwardingUrlId {
        #[serde(rename = "forwarding_url")]
        ForwardingUrl,
    }

    impl ::std::fmt::Display for ZonesForwardingUrlId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ForwardingUrl => f.write_str("forwarding_url"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesForwardingUrlId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "forwarding_url" => Ok(Self::ForwardingUrl),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesForwardingUrlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesForwardingUrlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesForwardingUrlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesForwardingUrlValue {
            status_code: ::std::result::Result<
                ::std::option::Option<super::ZonesForwardingUrlValueStatusCode>,
                ::std::string::String,
            >,
            url: ::std::result::Result<
                ::std::option::Option<super::ZonesForwardingUrlValueUrl>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesForwardingUrlValue {
            fn default() -> Self {
                Self {
                    status_code: Ok(Default::default()),
                    url: Ok(Default::default()),
                }
            }
        }

        impl ZonesForwardingUrlValue {
            pub fn status_code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesForwardingUrlValueStatusCode>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.status_code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status_code: {e}"));
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesForwardingUrlValueUrl>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for url: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesForwardingUrlValue> for super::ZonesForwardingUrlValue {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesForwardingUrlValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    status_code: value.status_code?,
                    url: value.url?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesForwardingUrlValue> for ZonesForwardingUrlValue {
            fn from(value: super::ZonesForwardingUrlValue) -> Self {
                Self {
                    status_code: Ok(value.status_code),
                    url: Ok(value.url),
                }
            }
        }

    ///The status code to use for the URL redirect. 301 is a permanent
    ///redirect. 302 is a temporary redirect.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The status code to use for the URL redirect. 301 is a
    /// permanent\nredirect. 302 is a temporary redirect.\n",
    ///  "examples": [
    ///    "temporary"
    ///  ],
    ///  "type": "integer",
    ///  "enum": [
    ///    301,
    ///    302
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesForwardingUrlValueStatusCode(i64);

    impl ::std::ops::Deref for ZonesForwardingUrlValueStatusCode {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesForwardingUrlValueStatusCode> for i64 {
        fn from(value: ZonesForwardingUrlValueStatusCode) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<i64> for ZonesForwardingUrlValueStatusCode {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: i64) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if ![301_i64, 302_i64].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesForwardingUrlValueStatusCode {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

    ///The URL to redirect the request to.
    ///Notes: ${num} refers to the position of '*' in the constraint value.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The URL to redirect the request to.\nNotes: ${num}
    /// refers to the position of '*' in the constraint value.",
    ///  "examples": [
    ///    "http://www.example.com/somewhere/$1/astring/$2/anotherstring/$3"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 1500,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesForwardingUrlValueUrl(::std::string::String);

    impl ::std::ops::Deref for ZonesForwardingUrlValueUrl {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesForwardingUrlValueUrl> for ::std::string::String {
        fn from(value: ZonesForwardingUrlValueUrl) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesForwardingUrlValueUrl {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() > 1500usize {
                return Err("longer than 1500 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesForwardingUrlValueUrl {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesForwardingUrlValueUrl {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesForwardingUrlValueUrl {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesForwardingUrlValueUrl {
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

        #[derive(Clone, Debug)]
        pub struct ZonesH2Prioritization {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesH2PrioritizationId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesH2PrioritizationValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesH2Prioritization {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesH2Prioritization {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesH2PrioritizationId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesH2PrioritizationValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesH2Prioritization> for super::ZonesH2Prioritization {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesH2Prioritization,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesH2Prioritization> for ZonesH2Prioritization {
            fn from(value: super::ZonesH2Prioritization) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesH2PrioritizationId {
        #[serde(rename = "h2_prioritization")]
        H2Prioritization,
    }

    impl ::std::fmt::Display for ZonesH2PrioritizationId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::H2Prioritization => f.write_str("h2_prioritization"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesH2PrioritizationId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "h2_prioritization" => Ok(Self::H2Prioritization),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesH2PrioritizationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesH2PrioritizationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesH2PrioritizationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesHostHeaderOverride {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesHostHeaderOverrideId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesHostHeaderOverrideValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesHostHeaderOverride {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesHostHeaderOverride {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesHostHeaderOverrideId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesHostHeaderOverrideValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesHostHeaderOverride> for super::ZonesHostHeaderOverride {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesHostHeaderOverride,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesHostHeaderOverride> for ZonesHostHeaderOverride {
            fn from(value: super::ZonesHostHeaderOverride) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesHostHeaderOverrideId {
        #[serde(rename = "host_header_override")]
        HostHeaderOverride,
    }

    impl ::std::fmt::Display for ZonesHostHeaderOverrideId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::HostHeaderOverride => f.write_str("host_header_override"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesHostHeaderOverrideId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "host_header_override" => Ok(Self::HostHeaderOverride),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesHostHeaderOverrideId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesHostHeaderOverrideId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesHostHeaderOverrideId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The hostname to use in the `Host` header
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The hostname to use in the `Host` header",
    ///  "examples": [
    ///    "example.com"
    ///  ],
    ///  "type": "string",
    ///  "minLength": 1,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesHostHeaderOverrideValue(::std::string::String);

    impl ::std::ops::Deref for ZonesHostHeaderOverrideValue {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesHostHeaderOverrideValue> for ::std::string::String {
        fn from(value: ZonesHostHeaderOverrideValue) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesHostHeaderOverrideValue {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesHostHeaderOverrideValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesHostHeaderOverrideValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesHostHeaderOverrideValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesHostHeaderOverrideValue {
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

        #[derive(Clone, Debug)]
        pub struct ZonesHotlinkProtection {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesHotlinkProtectionId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesHotlinkProtectionValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesHotlinkProtection {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesHotlinkProtection {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesHotlinkProtectionId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesHotlinkProtectionValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesHotlinkProtection> for super::ZonesHotlinkProtection {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesHotlinkProtection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesHotlinkProtection> for ZonesHotlinkProtection {
            fn from(value: super::ZonesHotlinkProtection) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesHotlinkProtectionId {
        #[serde(rename = "hotlink_protection")]
        HotlinkProtection,
    }

    impl ::std::fmt::Display for ZonesHotlinkProtectionId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::HotlinkProtection => f.write_str("hotlink_protection"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesHotlinkProtectionId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "hotlink_protection" => Ok(Self::HotlinkProtection),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesHotlinkProtectionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesHotlinkProtectionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesHotlinkProtectionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesHttp2 {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesHttp2Id, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesHttp2Value, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesHttp2 {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesHttp2 {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesHttp2Id>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesHttp2Value>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesHttp2> for super::ZonesHttp2 {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesHttp2,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesHttp2> for ZonesHttp2 {
            fn from(value: super::ZonesHttp2) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesHttp2Id {
        #[serde(rename = "http2")]
        Http2,
    }

    impl ::std::fmt::Display for ZonesHttp2Id {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Http2 => f.write_str("http2"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesHttp2Id {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "http2" => Ok(Self::Http2),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesHttp2Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesHttp2Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesHttp2Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesHttp3 {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesHttp3Id, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesHttp3Value, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesHttp3 {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesHttp3 {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesHttp3Id>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesHttp3Value>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesHttp3> for super::ZonesHttp3 {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesHttp3,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesHttp3> for ZonesHttp3 {
            fn from(value: super::ZonesHttp3) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesHttp3Id {
        #[serde(rename = "http3")]
        Http3,
    }

    impl ::std::fmt::Display for ZonesHttp3Id {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Http3 => f.write_str("http3"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesHttp3Id {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "http3" => Ok(Self::Http3),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesHttp3Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesHttp3Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesHttp3Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesImageResizing {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesImageResizingId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesImageResizingValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesImageResizing {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesImageResizing {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesImageResizingId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesImageResizingValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesImageResizing> for super::ZonesImageResizing {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesImageResizing,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesImageResizing> for ZonesImageResizing {
            fn from(value: super::ZonesImageResizing) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesImageResizingId {
        #[serde(rename = "image_resizing")]
        ImageResizing,
    }

    impl ::std::fmt::Display for ZonesImageResizingId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ImageResizing => f.write_str("image_resizing"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesImageResizingId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "image_resizing" => Ok(Self::ImageResizing),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesImageResizingId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesImageResizingId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesImageResizingId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesIpGeolocation {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesIpGeolocationId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesIpGeolocationValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesIpGeolocation {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesIpGeolocation {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIpGeolocationId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIpGeolocationValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesIpGeolocation> for super::ZonesIpGeolocation {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesIpGeolocation,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesIpGeolocation> for ZonesIpGeolocation {
            fn from(value: super::ZonesIpGeolocation) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesIpGeolocationId {
        #[serde(rename = "ip_geolocation")]
        IpGeolocation,
    }

    impl ::std::fmt::Display for ZonesIpGeolocationId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::IpGeolocation => f.write_str("ip_geolocation"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesIpGeolocationId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "ip_geolocation" => Ok(Self::IpGeolocation),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesIpGeolocationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesIpGeolocationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesIpGeolocationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesIpv6 {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesIpv6Id, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesIpv6Value, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesIpv6 {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesIpv6 {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesIpv6Id>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesIpv6Value>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesIpv6> for super::ZonesIpv6 {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesIpv6,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesIpv6> for ZonesIpv6 {
            fn from(value: super::ZonesIpv6) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesIpv6Id {
        #[serde(rename = "ipv6")]
        Ipv6,
    }

    impl ::std::fmt::Display for ZonesIpv6Id {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Ipv6 => f.write_str("ipv6"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesIpv6Id {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "ipv6" => Ok(Self::Ipv6),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesIpv6Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesIpv6Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesIpv6Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesMaxUpload {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesMaxUploadId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesMaxUploadValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesMaxUpload {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesMaxUpload {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMaxUploadId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMaxUploadValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesMaxUpload> for super::ZonesMaxUpload {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesMaxUpload,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesMaxUpload> for ZonesMaxUpload {
            fn from(value: super::ZonesMaxUpload) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesMaxUploadId {
        #[serde(rename = "max_upload")]
        MaxUpload,
    }

    impl ::std::fmt::Display for ZonesMaxUploadId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::MaxUpload => f.write_str("max_upload"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesMaxUploadId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "max_upload" => Ok(Self::MaxUpload),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesMaxUploadId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesMaxUploadId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesMaxUploadId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///Value of the zone setting.
    ///Notes: The size depends on the plan level of the zone. (Enterprise =
    /// 500, Business = 200, Pro = 100, Free = 100)
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Value of the zone setting.\nNotes: The size depends on
    /// the plan level of the zone. (Enterprise = 500, Business = 200, Pro =
    /// 100, Free = 100)",
    ///  "type": "integer",
    ///  "enum": [
    ///    100,
    ///    125,
    ///    150,
    ///    175,
    ///    200,
    ///    225,
    ///    250,
    ///    275,
    ///    300,
    ///    325,
    ///    350,
    ///    375,
    ///    400,
    ///    425,
    ///    450,
    ///    475,
    ///    500,
    ///    1000
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesMaxUploadValue(i64);

    impl ::std::ops::Deref for ZonesMaxUploadValue {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesMaxUploadValue> for i64 {
        fn from(value: ZonesMaxUploadValue) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<i64> for ZonesMaxUploadValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: i64) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if ![
                100_i64, 125_i64, 150_i64, 175_i64, 200_i64, 225_i64, 250_i64, 275_i64, 300_i64,
                325_i64, 350_i64, 375_i64, 400_i64, 425_i64, 450_i64, 475_i64, 500_i64, 1000_i64,
            ]
            .contains(&value)
            {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesMaxUploadValue {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

    ///`ZonesMessages`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    []
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "uniqueItems": true,
    ///    "required": [
    ///      "code",
    ///      "message"
    ///    ],
    ///    "properties": {
    ///      "code": {
    ///        "type": "integer",
    ///        "minimum": 1000.0
    ///      },
    ///      "message": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesMessages(pub ::std::vec::Vec<ZonesMessagesItem>);

    impl ::std::ops::Deref for ZonesMessages {
        type Target = ::std::vec::Vec<ZonesMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<ZonesMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesMessages> for ::std::vec::Vec<ZonesMessagesItem> {
        fn from(value: ZonesMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ZonesMessagesItem>> for ZonesMessages {
        fn from(value: ::std::vec::Vec<ZonesMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    message: Err("no value supplied for message".to_string()),
                }
            }
        }

        impl ZonesMessagesItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesMessagesItem> for super::ZonesMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    message: value.message?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesMessagesItem> for ZonesMessagesItem {
            fn from(value: super::ZonesMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    message: Ok(value.message),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesMinTlsVersion {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesMinTlsVersionId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesMinTlsVersionValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesMinTlsVersion {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesMinTlsVersion {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMinTlsVersionId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMinTlsVersionValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesMinTlsVersion> for super::ZonesMinTlsVersion {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesMinTlsVersion,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesMinTlsVersion> for ZonesMinTlsVersion {
            fn from(value: super::ZonesMinTlsVersion) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesMinTlsVersionId {
        #[serde(rename = "min_tls_version")]
        MinTlsVersion,
    }

    impl ::std::fmt::Display for ZonesMinTlsVersionId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::MinTlsVersion => f.write_str("min_tls_version"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesMinTlsVersionId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "min_tls_version" => Ok(Self::MinTlsVersion),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesMinTlsVersionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesMinTlsVersionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesMinTlsVersionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesMirage {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesMirageId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesMirageValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesMirage {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesMirage {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesMirageId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesMirageValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesMirage> for super::ZonesMirage {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesMirage,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesMirage> for ZonesMirage {
            fn from(value: super::ZonesMirage) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesMirageId {
        #[serde(rename = "mirage")]
        Mirage,
    }

    impl ::std::fmt::Display for ZonesMirageId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Mirage => f.write_str("mirage"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesMirageId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "mirage" => Ok(Self::Mirage),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesMirageId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesMirageId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesMirageId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The timestamp of when the Page Rule was last modified.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The timestamp of when the Page Rule was last
    /// modified.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2014-01-01T05:20:00.12345Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesModifiedOn(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for ZonesModifiedOn {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesModifiedOn> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: ZonesModifiedOn) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for ZonesModifiedOn {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZonesModifiedOn {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesModifiedOn {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZonesModifiedOn {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesModifiedOn {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    impl ::std::convert::From<ZonesMultipleSettings> for ::std::vec::Vec<ZonesMultipleSettingsItem> {
        fn from(value: ZonesMultipleSettings) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ZonesMultipleSettingsItem>> for ZonesMultipleSettings {
        fn from(value: ::std::vec::Vec<ZonesMultipleSettingsItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesMultipleSettingsItem {
            subtype_0: ::std::result::Result<
                ::std::option::Option<super::Zones0rtt>,
                ::std::string::String,
            >,
            subtype_1: ::std::result::Result<
                ::std::option::Option<super::ZonesAdvancedDdos>,
                ::std::string::String,
            >,
            subtype_2: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheRulesAegis>,
                ::std::string::String,
            >,
            subtype_3: ::std::result::Result<
                ::std::option::Option<super::ZonesAlwaysOnline>,
                ::std::string::String,
            >,
            subtype_4: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasAlwaysUseHttps>,
                ::std::string::String,
            >,
            subtype_5: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasAutomaticHttpsRewrites>,
                ::std::string::String,
            >,
            subtype_6: ::std::result::Result<
                ::std::option::Option<super::ZonesBrotli>,
                ::std::string::String,
            >,
            subtype_7: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasBrowserCacheTtl>,
                ::std::string::String,
            >,
            subtype_8: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasBrowserCheck>,
                ::std::string::String,
            >,
            subtype_9: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasCacheLevel>,
                ::std::string::String,
            >,
            subtype_10: ::std::result::Result<
                ::std::option::Option<super::ZonesChallengeTtl>,
                ::std::string::String,
            >,
            subtype_11: ::std::result::Result<
                ::std::option::Option<super::ZonesChinaNetworkEnabled>,
                ::std::string::String,
            >,
            subtype_12: ::std::result::Result<
                ::std::option::Option<super::ZonesContentConverter>,
                ::std::string::String,
            >,
            subtype_13: ::std::result::Result<
                ::std::option::Option<super::ZonesCiphers>,
                ::std::string::String,
            >,
            subtype_14: ::std::result::Result<
                ::std::option::Option<super::ZonesCnameFlattening>,
                ::std::string::String,
            >,
            subtype_15: ::std::result::Result<
                ::std::option::Option<super::ZonesDevelopmentMode>,
                ::std::string::String,
            >,
            subtype_16: ::std::result::Result<
                ::std::option::Option<super::ZonesEarlyHints>,
                ::std::string::String,
            >,
            subtype_17: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasEdgeCacheTtl>,
                ::std::string::String,
            >,
            subtype_18: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasEmailObfuscation>,
                ::std::string::String,
            >,
            subtype_19: ::std::result::Result<
                ::std::option::Option<super::ZonesH2Prioritization>,
                ::std::string::String,
            >,
            subtype_20: ::std::result::Result<
                ::std::option::Option<super::ZonesHotlinkProtection>,
                ::std::string::String,
            >,
            subtype_21: ::std::result::Result<
                ::std::option::Option<super::ZonesHttp2>,
                ::std::string::String,
            >,
            subtype_22: ::std::result::Result<
                ::std::option::Option<super::ZonesHttp3>,
                ::std::string::String,
            >,
            subtype_23: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasIpGeolocation>,
                ::std::string::String,
            >,
            subtype_24: ::std::result::Result<
                ::std::option::Option<super::ZonesIpv6>,
                ::std::string::String,
            >,
            subtype_25: ::std::result::Result<
                ::std::option::Option<super::ZonesMaxUpload>,
                ::std::string::String,
            >,
            subtype_26: ::std::result::Result<
                ::std::option::Option<super::ZonesMinTlsVersion>,
                ::std::string::String,
            >,
            subtype_27: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasMirage>,
                ::std::string::String,
            >,
            subtype_28: ::std::result::Result<
                ::std::option::Option<super::ZonesNel>,
                ::std::string::String,
            >,
            subtype_29: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasOpportunisticEncryption>,
                ::std::string::String,
            >,
            subtype_30: ::std::result::Result<
                ::std::option::Option<super::ZonesOpportunisticOnion>,
                ::std::string::String,
            >,
            subtype_31: ::std::result::Result<
                ::std::option::Option<super::ZonesOrangeToOrange>,
                ::std::string::String,
            >,
            subtype_32: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasOriginErrorPagePassThru>,
                ::std::string::String,
            >,
            subtype_33: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheRulesOriginH2MaxStreams>,
                ::std::string::String,
            >,
            subtype_34: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheRulesOriginMaxHttpVersion>,
                ::std::string::String,
            >,
            subtype_35: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasPolish>,
                ::std::string::String,
            >,
            subtype_36: ::std::result::Result<
                ::std::option::Option<super::ZonesPrefetchPreload>,
                ::std::string::String,
            >,
            subtype_37: ::std::result::Result<
                ::std::option::Option<super::ZonesPrivacyPass>,
                ::std::string::String,
            >,
            subtype_38: ::std::result::Result<
                ::std::option::Option<super::ZonesProxyReadTimeout>,
                ::std::string::String,
            >,
            subtype_39: ::std::result::Result<
                ::std::option::Option<super::ZonesPseudoIpv4>,
                ::std::string::String,
            >,
            subtype_40: ::std::result::Result<
                ::std::option::Option<super::ZonesReplaceInsecureJs>,
                ::std::string::String,
            >,
            subtype_41: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasResponseBuffering>,
                ::std::string::String,
            >,
            subtype_42: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasRocketLoader>,
                ::std::string::String,
            >,
            subtype_43: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasAutomaticPlatformOptimization>,
                ::std::string::String,
            >,
            subtype_44: ::std::result::Result<
                ::std::option::Option<super::ZonesSecurityHeader>,
                ::std::string::String,
            >,
            subtype_45: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasSecurityLevel>,
                ::std::string::String,
            >,
            subtype_46: ::std::result::Result<
                ::std::option::Option<super::ZonesServerSideExclude>,
                ::std::string::String,
            >,
            subtype_47: ::std::result::Result<
                ::std::option::Option<super::ZonesSha1Support>,
                ::std::string::String,
            >,
            subtype_48: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasSortQueryStringForCache>,
                ::std::string::String,
            >,
            subtype_49: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasSsl>,
                ::std::string::String,
            >,
            subtype_50: ::std::result::Result<
                ::std::option::Option<super::ZonesSslRecommender>,
                ::std::string::String,
            >,
            subtype_51: ::std::result::Result<
                ::std::option::Option<super::ZonesTls12Only>,
                ::std::string::String,
            >,
            subtype_52: ::std::result::Result<
                ::std::option::Option<super::ZonesTls13>,
                ::std::string::String,
            >,
            subtype_53: ::std::result::Result<
                ::std::option::Option<super::ZonesTlsClientAuth>,
                ::std::string::String,
            >,
            subtype_54: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasTrueClientIpHeader>,
                ::std::string::String,
            >,
            subtype_55: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasWaf>,
                ::std::string::String,
            >,
            subtype_56: ::std::result::Result<
                ::std::option::Option<super::ZonesWebp>,
                ::std::string::String,
            >,
            subtype_57: ::std::result::Result<
                ::std::option::Option<super::ZonesWebsockets>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesMultipleSettingsItem {
            fn default() -> Self {
                Self {
                    subtype_0: Ok(Default::default()),
                    subtype_1: Ok(Default::default()),
                    subtype_2: Ok(Default::default()),
                    subtype_3: Ok(Default::default()),
                    subtype_4: Ok(Default::default()),
                    subtype_5: Ok(Default::default()),
                    subtype_6: Ok(Default::default()),
                    subtype_7: Ok(Default::default()),
                    subtype_8: Ok(Default::default()),
                    subtype_9: Ok(Default::default()),
                    subtype_10: Ok(Default::default()),
                    subtype_11: Ok(Default::default()),
                    subtype_12: Ok(Default::default()),
                    subtype_13: Ok(Default::default()),
                    subtype_14: Ok(Default::default()),
                    subtype_15: Ok(Default::default()),
                    subtype_16: Ok(Default::default()),
                    subtype_17: Ok(Default::default()),
                    subtype_18: Ok(Default::default()),
                    subtype_19: Ok(Default::default()),
                    subtype_20: Ok(Default::default()),
                    subtype_21: Ok(Default::default()),
                    subtype_22: Ok(Default::default()),
                    subtype_23: Ok(Default::default()),
                    subtype_24: Ok(Default::default()),
                    subtype_25: Ok(Default::default()),
                    subtype_26: Ok(Default::default()),
                    subtype_27: Ok(Default::default()),
                    subtype_28: Ok(Default::default()),
                    subtype_29: Ok(Default::default()),
                    subtype_30: Ok(Default::default()),
                    subtype_31: Ok(Default::default()),
                    subtype_32: Ok(Default::default()),
                    subtype_33: Ok(Default::default()),
                    subtype_34: Ok(Default::default()),
                    subtype_35: Ok(Default::default()),
                    subtype_36: Ok(Default::default()),
                    subtype_37: Ok(Default::default()),
                    subtype_38: Ok(Default::default()),
                    subtype_39: Ok(Default::default()),
                    subtype_40: Ok(Default::default()),
                    subtype_41: Ok(Default::default()),
                    subtype_42: Ok(Default::default()),
                    subtype_43: Ok(Default::default()),
                    subtype_44: Ok(Default::default()),
                    subtype_45: Ok(Default::default()),
                    subtype_46: Ok(Default::default()),
                    subtype_47: Ok(Default::default()),
                    subtype_48: Ok(Default::default()),
                    subtype_49: Ok(Default::default()),
                    subtype_50: Ok(Default::default()),
                    subtype_51: Ok(Default::default()),
                    subtype_52: Ok(Default::default()),
                    subtype_53: Ok(Default::default()),
                    subtype_54: Ok(Default::default()),
                    subtype_55: Ok(Default::default()),
                    subtype_56: Ok(Default::default()),
                    subtype_57: Ok(Default::default()),
                }
            }
        }

        impl ZonesMultipleSettingsItem {
            pub fn subtype_0<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Zones0rtt>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_0 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_0: {e}"));
                self
            }
            pub fn subtype_1<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesAdvancedDdos>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_1 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_1: {e}"));
                self
            }
            pub fn subtype_2<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheRulesAegis>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_2 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_2: {e}"));
                self
            }
            pub fn subtype_3<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesAlwaysOnline>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_3 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_3: {e}"));
                self
            }
            pub fn subtype_4<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasAlwaysUseHttps>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_4 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_4: {e}"));
                self
            }
            pub fn subtype_5<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasAutomaticHttpsRewrites>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_5 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_5: {e}"));
                self
            }
            pub fn subtype_6<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesBrotli>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_6 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_6: {e}"));
                self
            }
            pub fn subtype_7<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasBrowserCacheTtl>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_7 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_7: {e}"));
                self
            }
            pub fn subtype_8<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasBrowserCheck>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_8 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_8: {e}"));
                self
            }
            pub fn subtype_9<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasCacheLevel>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_9 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_9: {e}"));
                self
            }
            pub fn subtype_10<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesChallengeTtl>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_10 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_10: {e}"));
                self
            }
            pub fn subtype_11<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesChinaNetworkEnabled>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_11 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_11: {e}"));
                self
            }
            pub fn subtype_12<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesContentConverter>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_12 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_12: {e}"));
                self
            }
            pub fn subtype_13<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCiphers>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_13 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_13: {e}"));
                self
            }
            pub fn subtype_14<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCnameFlattening>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_14 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_14: {e}"));
                self
            }
            pub fn subtype_15<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesDevelopmentMode>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_15 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_15: {e}"));
                self
            }
            pub fn subtype_16<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesEarlyHints>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_16 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_16: {e}"));
                self
            }
            pub fn subtype_17<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasEdgeCacheTtl>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_17 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_17: {e}"));
                self
            }
            pub fn subtype_18<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasEmailObfuscation>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_18 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_18: {e}"));
                self
            }
            pub fn subtype_19<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesH2Prioritization>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_19 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_19: {e}"));
                self
            }
            pub fn subtype_20<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesHotlinkProtection>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_20 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_20: {e}"));
                self
            }
            pub fn subtype_21<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesHttp2>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_21 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_21: {e}"));
                self
            }
            pub fn subtype_22<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesHttp3>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_22 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_22: {e}"));
                self
            }
            pub fn subtype_23<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasIpGeolocation>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_23 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_23: {e}"));
                self
            }
            pub fn subtype_24<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIpv6>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_24 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_24: {e}"));
                self
            }
            pub fn subtype_25<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesMaxUpload>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_25 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_25: {e}"));
                self
            }
            pub fn subtype_26<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesMinTlsVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_26 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_26: {e}"));
                self
            }
            pub fn subtype_27<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasMirage>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_27 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_27: {e}"));
                self
            }
            pub fn subtype_28<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesNel>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_28 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_28: {e}"));
                self
            }
            pub fn subtype_29<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasOpportunisticEncryption>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_29 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_29: {e}"));
                self
            }
            pub fn subtype_30<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesOpportunisticOnion>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_30 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_30: {e}"));
                self
            }
            pub fn subtype_31<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesOrangeToOrange>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_31 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_31: {e}"));
                self
            }
            pub fn subtype_32<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasOriginErrorPagePassThru>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_32 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_32: {e}"));
                self
            }
            pub fn subtype_33<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheRulesOriginH2MaxStreams>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_33 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_33: {e}"));
                self
            }
            pub fn subtype_34<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheRulesOriginMaxHttpVersion>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_34 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_34: {e}"));
                self
            }
            pub fn subtype_35<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasPolish>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_35 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_35: {e}"));
                self
            }
            pub fn subtype_36<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesPrefetchPreload>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_36 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_36: {e}"));
                self
            }
            pub fn subtype_37<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesPrivacyPass>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_37 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_37: {e}"));
                self
            }
            pub fn subtype_38<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesProxyReadTimeout>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_38 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_38: {e}"));
                self
            }
            pub fn subtype_39<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesPseudoIpv4>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_39 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_39: {e}"));
                self
            }
            pub fn subtype_40<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesReplaceInsecureJs>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_40 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_40: {e}"));
                self
            }
            pub fn subtype_41<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasResponseBuffering>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_41 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_41: {e}"));
                self
            }
            pub fn subtype_42<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasRocketLoader>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_42 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_42: {e}"));
                self
            }
            pub fn subtype_43<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasAutomaticPlatformOptimization>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_43 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_43: {e}"));
                self
            }
            pub fn subtype_44<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSecurityHeader>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_44 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_44: {e}"));
                self
            }
            pub fn subtype_45<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasSecurityLevel>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_45 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_45: {e}"));
                self
            }
            pub fn subtype_46<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesServerSideExclude>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_46 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_46: {e}"));
                self
            }
            pub fn subtype_47<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSha1Support>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_47 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_47: {e}"));
                self
            }
            pub fn subtype_48<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasSortQueryStringForCache>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_48 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_48: {e}"));
                self
            }
            pub fn subtype_49<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasSsl>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_49 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_49: {e}"));
                self
            }
            pub fn subtype_50<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSslRecommender>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_50 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_50: {e}"));
                self
            }
            pub fn subtype_51<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesTls12Only>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_51 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_51: {e}"));
                self
            }
            pub fn subtype_52<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesTls13>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_52 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_52: {e}"));
                self
            }
            pub fn subtype_53<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesTlsClientAuth>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_53 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_53: {e}"));
                self
            }
            pub fn subtype_54<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasTrueClientIpHeader>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_54 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_54: {e}"));
                self
            }
            pub fn subtype_55<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasWaf>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_55 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_55: {e}"));
                self
            }
            pub fn subtype_56<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesWebp>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_56 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_56: {e}"));
                self
            }
            pub fn subtype_57<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesWebsockets>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_57 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_57: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesMultipleSettingsItem> for super::ZonesMultipleSettingsItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesMultipleSettingsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    subtype_0: value.subtype_0?,
                    subtype_1: value.subtype_1?,
                    subtype_2: value.subtype_2?,
                    subtype_3: value.subtype_3?,
                    subtype_4: value.subtype_4?,
                    subtype_5: value.subtype_5?,
                    subtype_6: value.subtype_6?,
                    subtype_7: value.subtype_7?,
                    subtype_8: value.subtype_8?,
                    subtype_9: value.subtype_9?,
                    subtype_10: value.subtype_10?,
                    subtype_11: value.subtype_11?,
                    subtype_12: value.subtype_12?,
                    subtype_13: value.subtype_13?,
                    subtype_14: value.subtype_14?,
                    subtype_15: value.subtype_15?,
                    subtype_16: value.subtype_16?,
                    subtype_17: value.subtype_17?,
                    subtype_18: value.subtype_18?,
                    subtype_19: value.subtype_19?,
                    subtype_20: value.subtype_20?,
                    subtype_21: value.subtype_21?,
                    subtype_22: value.subtype_22?,
                    subtype_23: value.subtype_23?,
                    subtype_24: value.subtype_24?,
                    subtype_25: value.subtype_25?,
                    subtype_26: value.subtype_26?,
                    subtype_27: value.subtype_27?,
                    subtype_28: value.subtype_28?,
                    subtype_29: value.subtype_29?,
                    subtype_30: value.subtype_30?,
                    subtype_31: value.subtype_31?,
                    subtype_32: value.subtype_32?,
                    subtype_33: value.subtype_33?,
                    subtype_34: value.subtype_34?,
                    subtype_35: value.subtype_35?,
                    subtype_36: value.subtype_36?,
                    subtype_37: value.subtype_37?,
                    subtype_38: value.subtype_38?,
                    subtype_39: value.subtype_39?,
                    subtype_40: value.subtype_40?,
                    subtype_41: value.subtype_41?,
                    subtype_42: value.subtype_42?,
                    subtype_43: value.subtype_43?,
                    subtype_44: value.subtype_44?,
                    subtype_45: value.subtype_45?,
                    subtype_46: value.subtype_46?,
                    subtype_47: value.subtype_47?,
                    subtype_48: value.subtype_48?,
                    subtype_49: value.subtype_49?,
                    subtype_50: value.subtype_50?,
                    subtype_51: value.subtype_51?,
                    subtype_52: value.subtype_52?,
                    subtype_53: value.subtype_53?,
                    subtype_54: value.subtype_54?,
                    subtype_55: value.subtype_55?,
                    subtype_56: value.subtype_56?,
                    subtype_57: value.subtype_57?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesMultipleSettingsItem> for ZonesMultipleSettingsItem {
            fn from(value: super::ZonesMultipleSettingsItem) -> Self {
                Self {
                    subtype_0: Ok(value.subtype_0),
                    subtype_1: Ok(value.subtype_1),
                    subtype_2: Ok(value.subtype_2),
                    subtype_3: Ok(value.subtype_3),
                    subtype_4: Ok(value.subtype_4),
                    subtype_5: Ok(value.subtype_5),
                    subtype_6: Ok(value.subtype_6),
                    subtype_7: Ok(value.subtype_7),
                    subtype_8: Ok(value.subtype_8),
                    subtype_9: Ok(value.subtype_9),
                    subtype_10: Ok(value.subtype_10),
                    subtype_11: Ok(value.subtype_11),
                    subtype_12: Ok(value.subtype_12),
                    subtype_13: Ok(value.subtype_13),
                    subtype_14: Ok(value.subtype_14),
                    subtype_15: Ok(value.subtype_15),
                    subtype_16: Ok(value.subtype_16),
                    subtype_17: Ok(value.subtype_17),
                    subtype_18: Ok(value.subtype_18),
                    subtype_19: Ok(value.subtype_19),
                    subtype_20: Ok(value.subtype_20),
                    subtype_21: Ok(value.subtype_21),
                    subtype_22: Ok(value.subtype_22),
                    subtype_23: Ok(value.subtype_23),
                    subtype_24: Ok(value.subtype_24),
                    subtype_25: Ok(value.subtype_25),
                    subtype_26: Ok(value.subtype_26),
                    subtype_27: Ok(value.subtype_27),
                    subtype_28: Ok(value.subtype_28),
                    subtype_29: Ok(value.subtype_29),
                    subtype_30: Ok(value.subtype_30),
                    subtype_31: Ok(value.subtype_31),
                    subtype_32: Ok(value.subtype_32),
                    subtype_33: Ok(value.subtype_33),
                    subtype_34: Ok(value.subtype_34),
                    subtype_35: Ok(value.subtype_35),
                    subtype_36: Ok(value.subtype_36),
                    subtype_37: Ok(value.subtype_37),
                    subtype_38: Ok(value.subtype_38),
                    subtype_39: Ok(value.subtype_39),
                    subtype_40: Ok(value.subtype_40),
                    subtype_41: Ok(value.subtype_41),
                    subtype_42: Ok(value.subtype_42),
                    subtype_43: Ok(value.subtype_43),
                    subtype_44: Ok(value.subtype_44),
                    subtype_45: Ok(value.subtype_45),
                    subtype_46: Ok(value.subtype_46),
                    subtype_47: Ok(value.subtype_47),
                    subtype_48: Ok(value.subtype_48),
                    subtype_49: Ok(value.subtype_49),
                    subtype_50: Ok(value.subtype_50),
                    subtype_51: Ok(value.subtype_51),
                    subtype_52: Ok(value.subtype_52),
                    subtype_53: Ok(value.subtype_53),
                    subtype_54: Ok(value.subtype_54),
                    subtype_55: Ok(value.subtype_55),
                    subtype_56: Ok(value.subtype_56),
                    subtype_57: Ok(value.subtype_57),
                }
            }
        }

    ///The domain name. Per [RFC 1035](https://datatracker.ietf.org/doc/html/rfc1035#section-2.3.4) the overall zone name can be up to 253 characters, with each segment ("label") not exceeding 63 characters.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The domain name. Per [RFC 1035](https://datatracker.ietf.org/doc/html/rfc1035#section-2.3.4) the overall zone name can be up to 253 characters, with each segment (\"label\") not exceeding 63 characters.",
    ///  "examples": [
    ///    "example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 253,
    ///  "pattern": "^([a-zA-Z0-9][\\-a-zA-Z0-9]*\\.)+[\\-a-zA-Z0-9]{2,20}$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesName(::std::string::String);

    impl ::std::ops::Deref for ZonesName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesName> for ::std::string::String {
        fn from(value: ZonesName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesName {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() > 253usize {
                return Err("longer than 253 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^([a-zA-Z0-9][\\-a-zA-Z0-9]*\\.)+[\\-a-zA-Z0-9]{2,20}$")
                        .unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err ("doesn't match pattern \"^([a-zA-Z0-9][\\-a-zA-Z0-9]*\\.)+[\\-a-zA-Z0-9]{2,20}$\"" . into ()) ;
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesName {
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

        #[derive(Clone, Debug)]
        pub struct ZonesNel {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesNelId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesNelValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesNel {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesNel {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesNelId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesNelValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesNel> for super::ZonesNel {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesNel,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesNel> for ZonesNel {
            fn from(value: super::ZonesNel) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesNelId {
        #[serde(rename = "nel")]
        Nel,
    }

    impl ::std::fmt::Display for ZonesNelId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Nel => f.write_str("nel"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesNelId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "nel" => Ok(Self::Nel),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesNelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesNelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesNelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesNelValue {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesNelValue {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                }
            }
        }

        impl ZonesNelValue {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesNelValue> for super::ZonesNelValue {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesNelValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesNelValue> for ZonesNelValue {
            fn from(value: super::ZonesNelValue) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesOpportunisticEncryption {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesOpportunisticEncryptionId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesOpportunisticEncryptionValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesOpportunisticEncryption {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesOpportunisticEncryption {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesOpportunisticEncryptionId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesOpportunisticEncryptionValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesOpportunisticEncryption> for super::ZonesOpportunisticEncryption {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesOpportunisticEncryption,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesOpportunisticEncryption> for ZonesOpportunisticEncryption {
            fn from(value: super::ZonesOpportunisticEncryption) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesOpportunisticEncryptionId {
        #[serde(rename = "opportunistic_encryption")]
        OpportunisticEncryption,
    }

    impl ::std::fmt::Display for ZonesOpportunisticEncryptionId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::OpportunisticEncryption => f.write_str("opportunistic_encryption"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesOpportunisticEncryptionId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "opportunistic_encryption" => Ok(Self::OpportunisticEncryption),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesOpportunisticEncryptionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesOpportunisticEncryptionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesOpportunisticEncryptionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesOpportunisticOnion {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesOpportunisticOnionId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value:
                ::std::result::Result<super::ZonesOpportunisticOnionValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesOpportunisticOnion {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesOpportunisticOnion {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesOpportunisticOnionId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesOpportunisticOnionValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesOpportunisticOnion> for super::ZonesOpportunisticOnion {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesOpportunisticOnion,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesOpportunisticOnion> for ZonesOpportunisticOnion {
            fn from(value: super::ZonesOpportunisticOnion) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesOpportunisticOnionId {
        #[serde(rename = "opportunistic_onion")]
        OpportunisticOnion,
    }

    impl ::std::fmt::Display for ZonesOpportunisticOnionId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::OpportunisticOnion => f.write_str("opportunistic_onion"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesOpportunisticOnionId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "opportunistic_onion" => Ok(Self::OpportunisticOnion),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesOpportunisticOnionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesOpportunisticOnionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesOpportunisticOnionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesOrangeToOrange {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesOrangeToOrangeId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesOrangeToOrangeValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesOrangeToOrange {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesOrangeToOrange {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesOrangeToOrangeId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesOrangeToOrangeValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesOrangeToOrange> for super::ZonesOrangeToOrange {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesOrangeToOrange,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesOrangeToOrange> for ZonesOrangeToOrange {
            fn from(value: super::ZonesOrangeToOrange) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesOrangeToOrangeId {
        #[serde(rename = "orange_to_orange")]
        OrangeToOrange,
    }

    impl ::std::fmt::Display for ZonesOrangeToOrangeId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::OrangeToOrange => f.write_str("orange_to_orange"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesOrangeToOrangeId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "orange_to_orange" => Ok(Self::OrangeToOrange),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesOrangeToOrangeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesOrangeToOrangeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesOrangeToOrangeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesOriginErrorPagePassThru {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesOriginErrorPagePassThruId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesOriginErrorPagePassThruValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesOriginErrorPagePassThru {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesOriginErrorPagePassThru {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesOriginErrorPagePassThruId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesOriginErrorPagePassThruValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesOriginErrorPagePassThru> for super::ZonesOriginErrorPagePassThru {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesOriginErrorPagePassThru,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesOriginErrorPagePassThru> for ZonesOriginErrorPagePassThru {
            fn from(value: super::ZonesOriginErrorPagePassThru) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesOriginErrorPagePassThruId {
        #[serde(rename = "origin_error_page_pass_thru")]
        OriginErrorPagePassThru,
    }

    impl ::std::fmt::Display for ZonesOriginErrorPagePassThruId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::OriginErrorPagePassThru => f.write_str("origin_error_page_pass_thru"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesOriginErrorPagePassThruId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "origin_error_page_pass_thru" => Ok(Self::OriginErrorPagePassThru),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesOriginErrorPagePassThruId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesOriginErrorPagePassThruId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesOriginErrorPagePassThruId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesPageRule {
            actions: ::std::result::Result<super::ZonesActions, ::std::string::String>,
            created_on: ::std::result::Result<super::ZonesCreatedOn, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasIdentifier, ::std::string::String>,
            modified_on: ::std::result::Result<super::ZonesModifiedOn, ::std::string::String>,
            priority: ::std::result::Result<super::ZonesPriority, ::std::string::String>,
            status: ::std::result::Result<super::ZonesStatus, ::std::string::String>,
            targets: ::std::result::Result<super::ZonesTargets, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesPageRule {
            fn default() -> Self {
                Self {
                    actions: Err("no value supplied for actions".to_string()),
                    created_on: Err("no value supplied for created_on".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Err("no value supplied for modified_on".to_string()),
                    priority: Err("no value supplied for priority".to_string()),
                    status: Err("no value supplied for status".to_string()),
                    targets: Err("no value supplied for targets".to_string()),
                }
            }
        }

        impl ZonesPageRule {
            pub fn actions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesActions>,
                T::Error: ::std::fmt::Display,
            {
                self.actions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for actions: {e}"));
                self
            }
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesCreatedOn>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesModifiedOn>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn priority<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesPriority>,
                T::Error: ::std::fmt::Display,
            {
                self.priority = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for priority: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesStatus>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn targets<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTargets>,
                T::Error: ::std::fmt::Display,
            {
                self.targets = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for targets: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesPageRule> for super::ZonesPageRule {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesPageRule,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    actions: value.actions?,
                    created_on: value.created_on?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    priority: value.priority?,
                    status: value.status?,
                    targets: value.targets?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesPageRule> for ZonesPageRule {
            fn from(value: super::ZonesPageRule) -> Self {
                Self {
                    actions: Ok(value.actions),
                    created_on: Ok(value.created_on),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    priority: Ok(value.priority),
                    status: Ok(value.status),
                    targets: Ok(value.targets),
                }
            }
        }

    ///Indicates whether the zone is only using Cloudflare DNS services. A
    ///true value means the zone will not receive security or performance
    ///benefits.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Indicates whether the zone is only using Cloudflare DNS
    /// services. A\ntrue value means the zone will not receive security or
    /// performance\nbenefits.\n",
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesPaused(pub bool);

    impl ::std::ops::Deref for ZonesPaused {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesPaused> for bool {
        fn from(value: ZonesPaused) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ZonesPaused {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZonesPaused {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesPaused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZonesPaused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesPaused {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesPolish {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesPolishId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesPolishValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesPolish {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesPolish {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesPolishId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesPolishValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesPolish> for super::ZonesPolish {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesPolish,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesPolish> for ZonesPolish {
            fn from(value: super::ZonesPolish) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesPolishId {
        #[serde(rename = "polish")]
        Polish,
    }

    impl ::std::fmt::Display for ZonesPolishId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Polish => f.write_str("polish"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesPolishId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "polish" => Ok(Self::Polish),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesPolishId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesPolishId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesPolishId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesPostBodyAccount {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesPostBodyAccount {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl ZonesPostBodyAccount {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesPostBodyAccount> for super::ZonesPostBodyAccount {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesPostBodyAccount,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::ZonesPostBodyAccount> for ZonesPostBodyAccount {
            fn from(value: super::ZonesPostBodyAccount) -> Self {
                Self { id: Ok(value.id) }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesPrefetchPreload {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesPrefetchPreloadId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesPrefetchPreloadValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesPrefetchPreload {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesPrefetchPreload {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesPrefetchPreloadId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesPrefetchPreloadValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesPrefetchPreload> for super::ZonesPrefetchPreload {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesPrefetchPreload,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesPrefetchPreload> for ZonesPrefetchPreload {
            fn from(value: super::ZonesPrefetchPreload) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesPrefetchPreloadId {
        #[serde(rename = "prefetch_preload")]
        PrefetchPreload,
    }

    impl ::std::fmt::Display for ZonesPrefetchPreloadId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PrefetchPreload => f.write_str("prefetch_preload"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesPrefetchPreloadId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "prefetch_preload" => Ok(Self::PrefetchPreload),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesPrefetchPreloadId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesPrefetchPreloadId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesPrefetchPreloadId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///The priority of the rule, used to define which Page Rule is processed
    ///over another. A higher number indicates a higher priority. For example,
    ///if you have a catch-all Page Rule (rule A: `/images/*`) but want a more
    ///specific Page Rule to take precedence (rule B: `/images/special/*`),
    ///specify a higher priority for rule B so it overrides rule A.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The priority of the rule, used to define which Page
    /// Rule is processed\nover another. A higher number indicates a higher
    /// priority. For example,\nif you have a catch-all Page Rule (rule A:
    /// `/images/*`) but want a more\nspecific Page Rule to take precedence
    /// (rule B: `/images/special/*`),\nspecify a higher priority for rule B so
    /// it overrides rule A.\n",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesPriority(pub i64);

    impl ::std::ops::Deref for ZonesPriority {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesPriority> for i64 {
        fn from(value: ZonesPriority) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ZonesPriority {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZonesPriority {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesPriority {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZonesPriority {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesPriority {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesPrivacyPass {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesPrivacyPassId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesPrivacyPassValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesPrivacyPass {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesPrivacyPass {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesPrivacyPassId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesPrivacyPassValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesPrivacyPass> for super::ZonesPrivacyPass {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesPrivacyPass,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesPrivacyPass> for ZonesPrivacyPass {
            fn from(value: super::ZonesPrivacyPass) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesPrivacyPassId {
        #[serde(rename = "privacy_pass")]
        PrivacyPass,
    }

    impl ::std::fmt::Display for ZonesPrivacyPassId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PrivacyPass => f.write_str("privacy_pass"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesPrivacyPassId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "privacy_pass" => Ok(Self::PrivacyPass),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesPrivacyPassId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesPrivacyPassId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesPrivacyPassId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesProxyReadTimeout {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesProxyReadTimeoutId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesProxyReadTimeoutValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesProxyReadTimeout {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesProxyReadTimeout {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesProxyReadTimeoutId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesProxyReadTimeoutValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesProxyReadTimeout> for super::ZonesProxyReadTimeout {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesProxyReadTimeout,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesProxyReadTimeout> for ZonesProxyReadTimeout {
            fn from(value: super::ZonesProxyReadTimeout) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesProxyReadTimeoutId {
        #[serde(rename = "proxy_read_timeout")]
        ProxyReadTimeout,
    }

    impl ::std::fmt::Display for ZonesProxyReadTimeoutId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ProxyReadTimeout => f.write_str("proxy_read_timeout"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesProxyReadTimeoutId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "proxy_read_timeout" => Ok(Self::ProxyReadTimeout),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesProxyReadTimeoutId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesProxyReadTimeoutId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesProxyReadTimeoutId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`ZonesProxyReadTimeoutValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Value of the zone setting.\nNotes: Value must be
    /// between 1 and 6000",
    ///  "type": "number"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesProxyReadTimeoutValue(pub f64);

    impl ::std::ops::Deref for ZonesProxyReadTimeoutValue {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesProxyReadTimeoutValue> for f64 {
        fn from(value: ZonesProxyReadTimeoutValue) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for ZonesProxyReadTimeoutValue {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZonesProxyReadTimeoutValue {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesProxyReadTimeoutValue {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZonesProxyReadTimeoutValue {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesProxyReadTimeoutValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesPseudoIpv4 {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesPseudoIpv4Id, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesPseudoIpv4Value, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesPseudoIpv4 {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesPseudoIpv4 {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesPseudoIpv4Id>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesPseudoIpv4Value>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesPseudoIpv4> for super::ZonesPseudoIpv4 {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesPseudoIpv4,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesPseudoIpv4> for ZonesPseudoIpv4 {
            fn from(value: super::ZonesPseudoIpv4) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesPseudoIpv4Id {
        #[serde(rename = "pseudo_ipv4")]
        PseudoIpv4,
    }

    impl ::std::fmt::Display for ZonesPseudoIpv4Id {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PseudoIpv4 => f.write_str("pseudo_ipv4"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesPseudoIpv4Id {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "pseudo_ipv4" => Ok(Self::PseudoIpv4),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesPseudoIpv4Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesPseudoIpv4Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesPseudoIpv4Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesReplaceInsecureJs {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesReplaceInsecureJsId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesReplaceInsecureJsValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesReplaceInsecureJs {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesReplaceInsecureJs {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesReplaceInsecureJsId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesReplaceInsecureJsValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesReplaceInsecureJs> for super::ZonesReplaceInsecureJs {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesReplaceInsecureJs,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesReplaceInsecureJs> for ZonesReplaceInsecureJs {
            fn from(value: super::ZonesReplaceInsecureJs) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesReplaceInsecureJsId {
        #[serde(rename = "replace_insecure_js")]
        ReplaceInsecureJs,
    }

    impl ::std::fmt::Display for ZonesReplaceInsecureJsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ReplaceInsecureJs => f.write_str("replace_insecure_js"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesReplaceInsecureJsId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "replace_insecure_js" => Ok(Self::ReplaceInsecureJs),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesReplaceInsecureJsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesReplaceInsecureJsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesReplaceInsecureJsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesResolveOverride {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesResolveOverrideId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesResolveOverride {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesResolveOverride {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesResolveOverrideId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesResolveOverride> for super::ZonesResolveOverride {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesResolveOverride,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesResolveOverride> for ZonesResolveOverride {
            fn from(value: super::ZonesResolveOverride) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesResolveOverrideId {
        #[serde(rename = "resolve_override")]
        ResolveOverride,
    }

    impl ::std::fmt::Display for ZonesResolveOverrideId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ResolveOverride => f.write_str("resolve_override"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesResolveOverrideId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "resolve_override" => Ok(Self::ResolveOverride),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesResolveOverrideId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesResolveOverrideId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesResolveOverrideId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesRespectStrongEtag {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesRespectStrongEtagId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesRespectStrongEtagValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesRespectStrongEtag {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesRespectStrongEtag {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesRespectStrongEtagId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesRespectStrongEtagValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesRespectStrongEtag> for super::ZonesRespectStrongEtag {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesRespectStrongEtag,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesRespectStrongEtag> for ZonesRespectStrongEtag {
            fn from(value: super::ZonesRespectStrongEtag) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesRespectStrongEtagId {
        #[serde(rename = "respect_strong_etag")]
        RespectStrongEtag,
    }

    impl ::std::fmt::Display for ZonesRespectStrongEtagId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::RespectStrongEtag => f.write_str("respect_strong_etag"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesRespectStrongEtagId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "respect_strong_etag" => Ok(Self::RespectStrongEtag),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesRespectStrongEtagId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesRespectStrongEtagId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesRespectStrongEtagId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesResponseBuffering {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesResponseBufferingId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesResponseBufferingValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesResponseBuffering {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesResponseBuffering {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesResponseBufferingId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesResponseBufferingValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesResponseBuffering> for super::ZonesResponseBuffering {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesResponseBuffering,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesResponseBuffering> for ZonesResponseBuffering {
            fn from(value: super::ZonesResponseBuffering) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesResponseBufferingId {
        #[serde(rename = "response_buffering")]
        ResponseBuffering,
    }

    impl ::std::fmt::Display for ZonesResponseBufferingId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ResponseBuffering => f.write_str("response_buffering"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesResponseBufferingId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "response_buffering" => Ok(Self::ResponseBuffering),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesResponseBufferingId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesResponseBufferingId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesResponseBufferingId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesResultInfo {
            count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            per_page: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_count: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            total_pages: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesResultInfo {
            fn default() -> Self {
                Self {
                    count: Ok(Default::default()),
                    page: Ok(Default::default()),
                    per_page: Ok(Default::default()),
                    total_count: Ok(Default::default()),
                    total_pages: Ok(Default::default()),
                }
            }
        }

        impl ZonesResultInfo {
            pub fn count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for count: {e}"));
                self
            }
            pub fn page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for page: {e}"));
                self
            }
            pub fn per_page<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.per_page = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for per_page: {e}"));
                self
            }
            pub fn total_count<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_count = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_count: {e}"));
                self
            }
            pub fn total_pages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.total_pages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for total_pages: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesResultInfo> for super::ZonesResultInfo {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesResultInfo,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    count: value.count?,
                    page: value.page?,
                    per_page: value.per_page?,
                    total_count: value.total_count?,
                    total_pages: value.total_pages?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesResultInfo> for ZonesResultInfo {
            fn from(value: super::ZonesResultInfo) -> Self {
                Self {
                    count: Ok(value.count),
                    page: Ok(value.page),
                    per_page: Ok(value.per_page),
                    total_count: Ok(value.total_count),
                    total_pages: Ok(value.total_pages),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesRocketLoader {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesRocketLoaderId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesRocketLoaderValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesRocketLoader {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesRocketLoader {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesRocketLoaderId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesRocketLoaderValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesRocketLoader> for super::ZonesRocketLoader {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesRocketLoader,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesRocketLoader> for ZonesRocketLoader {
            fn from(value: super::ZonesRocketLoader) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesRocketLoaderId {
        #[serde(rename = "rocket_loader")]
        RocketLoader,
    }

    impl ::std::fmt::Display for ZonesRocketLoaderId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::RocketLoader => f.write_str("rocket_loader"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesRocketLoaderId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "rocket_loader" => Ok(Self::RocketLoader),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesRocketLoaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesRocketLoaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesRocketLoaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasAlwaysUseHttps {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasAlwaysUseHttpsId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesAlwaysUseHttpsValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasAlwaysUseHttps {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasAlwaysUseHttps {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasAlwaysUseHttpsId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesAlwaysUseHttpsValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasAlwaysUseHttps> for super::ZonesSchemasAlwaysUseHttps {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasAlwaysUseHttps,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasAlwaysUseHttps> for ZonesSchemasAlwaysUseHttps {
            fn from(value: super::ZonesSchemasAlwaysUseHttps) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasAlwaysUseHttpsId {
        #[serde(rename = "always_use_https")]
        AlwaysUseHttps,
    }

    impl ::std::fmt::Display for ZonesSchemasAlwaysUseHttpsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::AlwaysUseHttps => f.write_str("always_use_https"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasAlwaysUseHttpsId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "always_use_https" => Ok(Self::AlwaysUseHttps),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasAlwaysUseHttpsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasAlwaysUseHttpsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasAlwaysUseHttpsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasApiResponseCommon {
            errors: ::std::result::Result<super::ZonesSchemasMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZonesSchemasMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesSchemasApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasApiResponseCommon>
            for super::ZonesSchemasApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasApiResponseCommon> for ZonesSchemasApiResponseCommon {
            fn from(value: super::ZonesSchemasApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasApiResponseCommonFailure {
            errors: ::std::result::Result<
                ::std::vec::Vec<super::ZonesSchemasApiResponseCommonFailureErrorsItem>,
                ::std::string::String,
            >,
            messages: ::std::result::Result<super::ZonesSchemasMessages, ::std::string::String>,
            result: ::std::result::Result<(), ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasApiResponseCommonFailure {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesSchemasApiResponseCommonFailure {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZonesSchemasApiResponseCommonFailureErrorsItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<()>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasApiResponseCommonFailure>
            for super::ZonesSchemasApiResponseCommonFailure
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasApiResponseCommonFailure,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasApiResponseCommonFailure>
            for ZonesSchemasApiResponseCommonFailure
        {
            fn from(value: super::ZonesSchemasApiResponseCommonFailure) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasApiResponseCommonFailureErrorsItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasApiResponseCommonFailureErrorsItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSchemasApiResponseCommonFailureErrorsItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl ZonesSchemasApiResponseCommonFailureErrorsItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn documentation_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.documentation_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for documentation_url: {e}")
                });
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<
                        super::ZonesSchemasApiResponseCommonFailureErrorsItemSource,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasApiResponseCommonFailureErrorsItem>
            for super::ZonesSchemasApiResponseCommonFailureErrorsItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasApiResponseCommonFailureErrorsItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasApiResponseCommonFailureErrorsItem>
            for ZonesSchemasApiResponseCommonFailureErrorsItem
        {
            fn from(value: super::ZonesSchemasApiResponseCommonFailureErrorsItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasApiResponseCommonFailureErrorsItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSchemasApiResponseCommonFailureErrorsItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl ZonesSchemasApiResponseCommonFailureErrorsItemSource {
            pub fn pointer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pointer = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for pointer: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasApiResponseCommonFailureErrorsItemSource>
            for super::ZonesSchemasApiResponseCommonFailureErrorsItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasApiResponseCommonFailureErrorsItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasApiResponseCommonFailureErrorsItemSource>
            for ZonesSchemasApiResponseCommonFailureErrorsItemSource
        {
            fn from(value: super::ZonesSchemasApiResponseCommonFailureErrorsItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasApiResponseSingle {
            errors: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            result: ::std::result::Result<
                super::ZonesSchemasApiResponseSingleResult,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasApiResponseSingle {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Err("no value supplied for result".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesSchemasApiResponseSingle {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasApiResponseSingleResult>,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasApiResponseSingle>
            for super::ZonesSchemasApiResponseSingle
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasApiResponseSingle,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasApiResponseSingle> for ZonesSchemasApiResponseSingle {
            fn from(value: super::ZonesSchemasApiResponseSingle) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasApiResponseSingleId {
            errors: ::std::result::Result<super::ZonesSchemasMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZonesSchemasMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasApiResponseSingleIdResult>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasApiResponseSingleId {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesSchemasApiResponseSingleId {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasApiResponseSingleIdResult>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasApiResponseSingleId>
            for super::ZonesSchemasApiResponseSingleId
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasApiResponseSingleId,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasApiResponseSingleId>
            for ZonesSchemasApiResponseSingleId
        {
            fn from(value: super::ZonesSchemasApiResponseSingleId) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasApiResponseSingleIdResult {
            id: ::std::result::Result<super::ZonesSchemasIdentifier, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasApiResponseSingleIdResult {
            fn default() -> Self {
                Self {
                    id: Err("no value supplied for id".to_string()),
                }
            }
        }

        impl ZonesSchemasApiResponseSingleIdResult {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasApiResponseSingleIdResult>
            for super::ZonesSchemasApiResponseSingleIdResult
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasApiResponseSingleIdResult,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasApiResponseSingleIdResult>
            for ZonesSchemasApiResponseSingleIdResult
        {
            fn from(value: super::ZonesSchemasApiResponseSingleIdResult) -> Self {
                Self { id: Ok(value.id) }
            }
        }

    ///`ZonesSchemasApiResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object"
    ///    },
    ///    {
    ///      "type": "string"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ZonesSchemasApiResponseSingleResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        String(::std::string::String),
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasAutomaticHttpsRewrites {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                super::ZonesSchemasAutomaticHttpsRewritesId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                super::ZonesAutomaticHttpsRewritesValue,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSchemasAutomaticHttpsRewrites {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasAutomaticHttpsRewrites {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasAutomaticHttpsRewritesId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesAutomaticHttpsRewritesValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasAutomaticHttpsRewrites>
            for super::ZonesSchemasAutomaticHttpsRewrites
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasAutomaticHttpsRewrites,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasAutomaticHttpsRewrites>
            for ZonesSchemasAutomaticHttpsRewrites
        {
            fn from(value: super::ZonesSchemasAutomaticHttpsRewrites) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasAutomaticHttpsRewritesId {
        #[serde(rename = "automatic_https_rewrites")]
        AutomaticHttpsRewrites,
    }

    impl ::std::fmt::Display for ZonesSchemasAutomaticHttpsRewritesId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::AutomaticHttpsRewrites => f.write_str("automatic_https_rewrites"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasAutomaticHttpsRewritesId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "automatic_https_rewrites" => Ok(Self::AutomaticHttpsRewrites),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasAutomaticHttpsRewritesId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasAutomaticHttpsRewritesId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasAutomaticHttpsRewritesId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasAutomaticPlatformOptimization {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                super::ZonesSchemasAutomaticPlatformOptimizationId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                super::ZonesAutomaticPlatformOptimization,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSchemasAutomaticPlatformOptimization {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasAutomaticPlatformOptimization {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasAutomaticPlatformOptimizationId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesAutomaticPlatformOptimization>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasAutomaticPlatformOptimization>
            for super::ZonesSchemasAutomaticPlatformOptimization
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasAutomaticPlatformOptimization,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasAutomaticPlatformOptimization>
            for ZonesSchemasAutomaticPlatformOptimization
        {
            fn from(value: super::ZonesSchemasAutomaticPlatformOptimization) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasAutomaticPlatformOptimizationId {
        #[serde(rename = "automatic_platform_optimization")]
        AutomaticPlatformOptimization,
    }

    impl ::std::fmt::Display for ZonesSchemasAutomaticPlatformOptimizationId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::AutomaticPlatformOptimization => {
                    f.write_str("automatic_platform_optimization")
                }
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasAutomaticPlatformOptimizationId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "automatic_platform_optimization" => Ok(Self::AutomaticPlatformOptimization),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasAutomaticPlatformOptimizationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasBase {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<::std::string::String, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<::serde_json::Value, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasBase {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasBase {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::serde_json::Value>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasBase> for super::ZonesSchemasBase {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasBase,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasBase> for ZonesSchemasBase {
            fn from(value: super::ZonesSchemasBase) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasBrowserCacheTtl {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasBrowserCacheTtlId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesBrowserCacheTtlValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasBrowserCacheTtl {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasBrowserCacheTtl {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasBrowserCacheTtlId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesBrowserCacheTtlValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasBrowserCacheTtl> for super::ZonesSchemasBrowserCacheTtl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasBrowserCacheTtl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasBrowserCacheTtl> for ZonesSchemasBrowserCacheTtl {
            fn from(value: super::ZonesSchemasBrowserCacheTtl) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasBrowserCacheTtlId {
        #[serde(rename = "browser_cache_ttl")]
        BrowserCacheTtl,
    }

    impl ::std::fmt::Display for ZonesSchemasBrowserCacheTtlId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::BrowserCacheTtl => f.write_str("browser_cache_ttl"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasBrowserCacheTtlId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "browser_cache_ttl" => Ok(Self::BrowserCacheTtl),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasBrowserCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasBrowserCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasBrowserCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasBrowserCheck {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasBrowserCheckId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesBrowserCheckValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasBrowserCheck {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasBrowserCheck {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasBrowserCheckId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesBrowserCheckValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasBrowserCheck> for super::ZonesSchemasBrowserCheck {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasBrowserCheck,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasBrowserCheck> for ZonesSchemasBrowserCheck {
            fn from(value: super::ZonesSchemasBrowserCheck) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasBrowserCheckId {
        #[serde(rename = "browser_check")]
        BrowserCheck,
    }

    impl ::std::fmt::Display for ZonesSchemasBrowserCheckId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::BrowserCheck => f.write_str("browser_check"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasBrowserCheckId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "browser_check" => Ok(Self::BrowserCheck),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasBrowserCheckId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasBrowserCheckId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasBrowserCheckId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasCacheLevel {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasCacheLevelId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesCacheLevelValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasCacheLevel {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasCacheLevel {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasCacheLevelId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesCacheLevelValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasCacheLevel> for super::ZonesSchemasCacheLevel {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasCacheLevel,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasCacheLevel> for ZonesSchemasCacheLevel {
            fn from(value: super::ZonesSchemasCacheLevel) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasCacheLevelId {
        #[serde(rename = "cache_level")]
        CacheLevel,
    }

    impl ::std::fmt::Display for ZonesSchemasCacheLevelId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CacheLevel => f.write_str("cache_level"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasCacheLevelId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "cache_level" => Ok(Self::CacheLevel),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasCacheLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasCacheLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasCacheLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasEdgeCacheTtl {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasEdgeCacheTtlId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesEdgeCacheTtlValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasEdgeCacheTtl {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasEdgeCacheTtl {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasEdgeCacheTtlId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesEdgeCacheTtlValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasEdgeCacheTtl> for super::ZonesSchemasEdgeCacheTtl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasEdgeCacheTtl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasEdgeCacheTtl> for ZonesSchemasEdgeCacheTtl {
            fn from(value: super::ZonesSchemasEdgeCacheTtl) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasEdgeCacheTtlId {
        #[serde(rename = "edge_cache_ttl")]
        EdgeCacheTtl,
    }

    impl ::std::fmt::Display for ZonesSchemasEdgeCacheTtlId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::EdgeCacheTtl => f.write_str("edge_cache_ttl"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasEdgeCacheTtlId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "edge_cache_ttl" => Ok(Self::EdgeCacheTtl),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasEdgeCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasEdgeCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasEdgeCacheTtlId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasEmailObfuscation {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasEmailObfuscationId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesEmailObfuscationValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasEmailObfuscation {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasEmailObfuscation {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasEmailObfuscationId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesEmailObfuscationValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasEmailObfuscation> for super::ZonesSchemasEmailObfuscation {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasEmailObfuscation,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasEmailObfuscation> for ZonesSchemasEmailObfuscation {
            fn from(value: super::ZonesSchemasEmailObfuscation) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasEmailObfuscationId {
        #[serde(rename = "email_obfuscation")]
        EmailObfuscation,
    }

    impl ::std::fmt::Display for ZonesSchemasEmailObfuscationId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::EmailObfuscation => f.write_str("email_obfuscation"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasEmailObfuscationId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "email_obfuscation" => Ok(Self::EmailObfuscation),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasEmailObfuscationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasEmailObfuscationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasEmailObfuscationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasIpGeolocation {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasIpGeolocationId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesIpGeolocationValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasIpGeolocation {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasIpGeolocation {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasIpGeolocationId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesIpGeolocationValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasIpGeolocation> for super::ZonesSchemasIpGeolocation {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasIpGeolocation,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasIpGeolocation> for ZonesSchemasIpGeolocation {
            fn from(value: super::ZonesSchemasIpGeolocation) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasIpGeolocationId {
        #[serde(rename = "ip_geolocation")]
        IpGeolocation,
    }

    impl ::std::fmt::Display for ZonesSchemasIpGeolocationId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::IpGeolocation => f.write_str("ip_geolocation"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasIpGeolocationId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "ip_geolocation" => Ok(Self::IpGeolocation),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasIpGeolocationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasIpGeolocationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasIpGeolocationId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`ZonesSchemasMessages`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    []
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "uniqueItems": true,
    ///    "required": [
    ///      "code",
    ///      "message"
    ///    ],
    ///    "properties": {
    ///      "code": {
    ///        "type": "integer",
    ///        "minimum": 1000.0
    ///      },
    ///      "documentation_url": {
    ///        "type": "string"
    ///      },
    ///      "message": {
    ///        "type": "string"
    ///      },
    ///      "source": {
    ///        "type": "object",
    ///        "properties": {
    ///          "pointer": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesSchemasMessages(pub ::std::vec::Vec<ZonesSchemasMessagesItem>);

    impl ::std::ops::Deref for ZonesSchemasMessages {
        type Target = ::std::vec::Vec<ZonesSchemasMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<ZonesSchemasMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesSchemasMessages> for ::std::vec::Vec<ZonesSchemasMessagesItem> {
        fn from(value: ZonesSchemasMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ZonesSchemasMessagesItem>> for ZonesSchemasMessages {
        fn from(value: ::std::vec::Vec<ZonesSchemasMessagesItem>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasMessagesItem {
            code: ::std::result::Result<i64, ::std::string::String>,
            documentation_url: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            message: ::std::result::Result<::std::string::String, ::std::string::String>,
            source: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasMessagesItemSource>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSchemasMessagesItem {
            fn default() -> Self {
                Self {
                    code: Err("no value supplied for code".to_string()),
                    documentation_url: Ok(Default::default()),
                    message: Err("no value supplied for message".to_string()),
                    source: Ok(Default::default()),
                }
            }
        }

        impl ZonesSchemasMessagesItem {
            pub fn code<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<i64>,
                T::Error: ::std::fmt::Display,
            {
                self.code = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for code: {e}"));
                self
            }
            pub fn documentation_url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.documentation_url = value.try_into().map_err(|e| {
                    format!("error converting supplied value for documentation_url: {e}")
                });
                self
            }
            pub fn message<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.message = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for message: {e}"));
                self
            }
            pub fn source<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasMessagesItemSource>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.source = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for source: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasMessagesItem> for super::ZonesSchemasMessagesItem {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasMessagesItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    code: value.code?,
                    documentation_url: value.documentation_url?,
                    message: value.message?,
                    source: value.source?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasMessagesItem> for ZonesSchemasMessagesItem {
            fn from(value: super::ZonesSchemasMessagesItem) -> Self {
                Self {
                    code: Ok(value.code),
                    documentation_url: Ok(value.documentation_url),
                    message: Ok(value.message),
                    source: Ok(value.source),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasMessagesItemSource {
            pointer: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSchemasMessagesItemSource {
            fn default() -> Self {
                Self {
                    pointer: Ok(Default::default()),
                }
            }
        }

        impl ZonesSchemasMessagesItemSource {
            pub fn pointer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.pointer = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for pointer: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasMessagesItemSource>
            for super::ZonesSchemasMessagesItemSource
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasMessagesItemSource,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    pointer: value.pointer?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasMessagesItemSource>
            for ZonesSchemasMessagesItemSource
        {
            fn from(value: super::ZonesSchemasMessagesItemSource) -> Self {
                Self {
                    pointer: Ok(value.pointer),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasMirage {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasMirageId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesMirageValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasMirage {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasMirage {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasMirageId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMirageValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasMirage> for super::ZonesSchemasMirage {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasMirage,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasMirage> for ZonesSchemasMirage {
            fn from(value: super::ZonesSchemasMirage) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasMirageId {
        #[serde(rename = "mirage")]
        Mirage,
    }

    impl ::std::fmt::Display for ZonesSchemasMirageId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Mirage => f.write_str("mirage"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasMirageId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "mirage" => Ok(Self::Mirage),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasMirageId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasMirageId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasMirageId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasOpportunisticEncryption {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                super::ZonesSchemasOpportunisticEncryptionId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                super::ZonesOpportunisticEncryptionValue,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSchemasOpportunisticEncryption {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasOpportunisticEncryption {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasOpportunisticEncryptionId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesOpportunisticEncryptionValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasOpportunisticEncryption>
            for super::ZonesSchemasOpportunisticEncryption
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasOpportunisticEncryption,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasOpportunisticEncryption>
            for ZonesSchemasOpportunisticEncryption
        {
            fn from(value: super::ZonesSchemasOpportunisticEncryption) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasOpportunisticEncryptionId {
        #[serde(rename = "opportunistic_encryption")]
        OpportunisticEncryption,
    }

    impl ::std::fmt::Display for ZonesSchemasOpportunisticEncryptionId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::OpportunisticEncryption => f.write_str("opportunistic_encryption"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasOpportunisticEncryptionId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "opportunistic_encryption" => Ok(Self::OpportunisticEncryption),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasOpportunisticEncryptionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasOpportunisticEncryptionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasOpportunisticEncryptionId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasOriginErrorPagePassThru {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                super::ZonesSchemasOriginErrorPagePassThruId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                super::ZonesOriginErrorPagePassThruValue,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSchemasOriginErrorPagePassThru {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasOriginErrorPagePassThru {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasOriginErrorPagePassThruId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesOriginErrorPagePassThruValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasOriginErrorPagePassThru>
            for super::ZonesSchemasOriginErrorPagePassThru
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasOriginErrorPagePassThru,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasOriginErrorPagePassThru>
            for ZonesSchemasOriginErrorPagePassThru
        {
            fn from(value: super::ZonesSchemasOriginErrorPagePassThru) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasOriginErrorPagePassThruId {
        #[serde(rename = "origin_error_page_pass_thru")]
        OriginErrorPagePassThru,
    }

    impl ::std::fmt::Display for ZonesSchemasOriginErrorPagePassThruId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::OriginErrorPagePassThru => f.write_str("origin_error_page_pass_thru"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasOriginErrorPagePassThruId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "origin_error_page_pass_thru" => Ok(Self::OriginErrorPagePassThru),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasOriginErrorPagePassThruId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasOriginErrorPagePassThruId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasOriginErrorPagePassThruId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasPolish {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasPolishId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesPolishValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasPolish {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasPolish {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasPolishId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesPolishValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasPolish> for super::ZonesSchemasPolish {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasPolish,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasPolish> for ZonesSchemasPolish {
            fn from(value: super::ZonesSchemasPolish) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasPolishId {
        #[serde(rename = "polish")]
        Polish,
    }

    impl ::std::fmt::Display for ZonesSchemasPolishId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Polish => f.write_str("polish"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasPolishId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "polish" => Ok(Self::Polish),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasPolishId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasPolishId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasPolishId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasResponseBuffering {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                super::ZonesSchemasResponseBufferingId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesResponseBufferingValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasResponseBuffering {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasResponseBuffering {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasResponseBufferingId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesResponseBufferingValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasResponseBuffering>
            for super::ZonesSchemasResponseBuffering
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasResponseBuffering,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasResponseBuffering> for ZonesSchemasResponseBuffering {
            fn from(value: super::ZonesSchemasResponseBuffering) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasResponseBufferingId {
        #[serde(rename = "response_buffering")]
        ResponseBuffering,
    }

    impl ::std::fmt::Display for ZonesSchemasResponseBufferingId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ResponseBuffering => f.write_str("response_buffering"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasResponseBufferingId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "response_buffering" => Ok(Self::ResponseBuffering),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasResponseBufferingId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasResponseBufferingId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasResponseBufferingId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasRocketLoader {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasRocketLoaderId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesRocketLoaderValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasRocketLoader {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasRocketLoader {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasRocketLoaderId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesRocketLoaderValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasRocketLoader> for super::ZonesSchemasRocketLoader {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasRocketLoader,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasRocketLoader> for ZonesSchemasRocketLoader {
            fn from(value: super::ZonesSchemasRocketLoader) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasRocketLoaderId {
        #[serde(rename = "rocket_loader")]
        RocketLoader,
    }

    impl ::std::fmt::Display for ZonesSchemasRocketLoaderId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::RocketLoader => f.write_str("rocket_loader"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasRocketLoaderId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "rocket_loader" => Ok(Self::RocketLoader),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasRocketLoaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasRocketLoaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasRocketLoaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasSecurityLevel {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasSecurityLevelId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesSecurityLevelValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasSecurityLevel {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasSecurityLevel {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasSecurityLevelId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSecurityLevelValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasSecurityLevel> for super::ZonesSchemasSecurityLevel {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasSecurityLevel,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasSecurityLevel> for ZonesSchemasSecurityLevel {
            fn from(value: super::ZonesSchemasSecurityLevel) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasSecurityLevelId {
        #[serde(rename = "security_level")]
        SecurityLevel,
    }

    impl ::std::fmt::Display for ZonesSchemasSecurityLevelId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::SecurityLevel => f.write_str("security_level"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasSecurityLevelId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "security_level" => Ok(Self::SecurityLevel),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasSecurityLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasSecurityLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasSecurityLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasSortQueryStringForCache {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                super::ZonesSchemasSortQueryStringForCacheId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                super::ZonesSortQueryStringForCacheValue,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSchemasSortQueryStringForCache {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasSortQueryStringForCache {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasSortQueryStringForCacheId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSortQueryStringForCacheValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasSortQueryStringForCache>
            for super::ZonesSchemasSortQueryStringForCache
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasSortQueryStringForCache,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasSortQueryStringForCache>
            for ZonesSchemasSortQueryStringForCache
        {
            fn from(value: super::ZonesSchemasSortQueryStringForCache) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasSortQueryStringForCacheId {
        #[serde(rename = "sort_query_string_for_cache")]
        SortQueryStringForCache,
    }

    impl ::std::fmt::Display for ZonesSchemasSortQueryStringForCacheId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::SortQueryStringForCache => f.write_str("sort_query_string_for_cache"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasSortQueryStringForCacheId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "sort_query_string_for_cache" => Ok(Self::SortQueryStringForCache),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasSortQueryStringForCacheId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasSortQueryStringForCacheId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasSortQueryStringForCacheId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasSsl {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasSslId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesSslValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasSsl {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasSsl {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasSslId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSslValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasSsl> for super::ZonesSchemasSsl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasSsl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasSsl> for ZonesSchemasSsl {
            fn from(value: super::ZonesSchemasSsl) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasSslId {
        #[serde(rename = "ssl")]
        Ssl,
    }

    impl ::std::fmt::Display for ZonesSchemasSslId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Ssl => f.write_str("ssl"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasSslId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "ssl" => Ok(Self::Ssl),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasSslId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasSslId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasSslId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasTrueClientIpHeader {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                super::ZonesSchemasTrueClientIpHeaderId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value:
                ::std::result::Result<super::ZonesTrueClientIpHeaderValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasTrueClientIpHeader {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasTrueClientIpHeader {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasTrueClientIpHeaderId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTrueClientIpHeaderValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasTrueClientIpHeader>
            for super::ZonesSchemasTrueClientIpHeader
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasTrueClientIpHeader,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasTrueClientIpHeader>
            for ZonesSchemasTrueClientIpHeader
        {
            fn from(value: super::ZonesSchemasTrueClientIpHeader) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasTrueClientIpHeaderId {
        #[serde(rename = "true_client_ip_header")]
        TrueClientIpHeader,
    }

    impl ::std::fmt::Display for ZonesSchemasTrueClientIpHeaderId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::TrueClientIpHeader => f.write_str("true_client_ip_header"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasTrueClientIpHeaderId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "true_client_ip_header" => Ok(Self::TrueClientIpHeader),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasTrueClientIpHeaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasTrueClientIpHeaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasTrueClientIpHeaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSchemasWaf {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSchemasWafId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesWafValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSchemasWaf {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSchemasWaf {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSchemasWafId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesWafValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSchemasWaf> for super::ZonesSchemasWaf {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSchemasWaf,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSchemasWaf> for ZonesSchemasWaf {
            fn from(value: super::ZonesSchemasWaf) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSchemasWafId {
        #[serde(rename = "waf")]
        Waf,
    }

    impl ::std::fmt::Display for ZonesSchemasWafId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Waf => f.write_str("waf"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSchemasWafId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "waf" => Ok(Self::Waf),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSchemasWafId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSchemasWafId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSchemasWafId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSecurityHeader {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSecurityHeaderId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesSecurityHeaderValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSecurityHeader {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSecurityHeader {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSecurityHeaderId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSecurityHeaderValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSecurityHeader> for super::ZonesSecurityHeader {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSecurityHeader,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSecurityHeader> for ZonesSecurityHeader {
            fn from(value: super::ZonesSecurityHeader) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSecurityHeaderId {
        #[serde(rename = "security_header")]
        SecurityHeader,
    }

    impl ::std::fmt::Display for ZonesSecurityHeaderId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::SecurityHeader => f.write_str("security_header"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSecurityHeaderId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "security_header" => Ok(Self::SecurityHeader),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSecurityHeaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSecurityHeaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSecurityHeaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSecurityHeaderValue {
            strict_transport_security: ::std::result::Result<
                ::std::option::Option<super::ZonesSecurityHeaderValueStrictTransportSecurity>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSecurityHeaderValue {
            fn default() -> Self {
                Self {
                    strict_transport_security: Ok(Default::default()),
                }
            }
        }

        impl ZonesSecurityHeaderValue {
            pub fn strict_transport_security<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSecurityHeaderValueStrictTransportSecurity>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.strict_transport_security = value.try_into().map_err(|e| {
                    format!("error converting supplied value for strict_transport_security: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSecurityHeaderValue> for super::ZonesSecurityHeaderValue {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSecurityHeaderValue,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    strict_transport_security: value.strict_transport_security?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSecurityHeaderValue> for ZonesSecurityHeaderValue {
            fn from(value: super::ZonesSecurityHeaderValue) -> Self {
                Self {
                    strict_transport_security: Ok(value.strict_transport_security),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSecurityHeaderValueStrictTransportSecurity {
            enabled: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            include_subdomains:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            max_age: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
            nosniff: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            preload: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSecurityHeaderValueStrictTransportSecurity {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                    include_subdomains: Ok(Default::default()),
                    max_age: Ok(Default::default()),
                    nosniff: Ok(Default::default()),
                    preload: Ok(Default::default()),
                }
            }
        }

        impl ZonesSecurityHeaderValueStrictTransportSecurity {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn include_subdomains<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.include_subdomains = value.try_into().map_err(|e| {
                    format!("error converting supplied value for include_subdomains: {e}")
                });
                self
            }
            pub fn max_age<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.max_age = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for max_age: {e}"));
                self
            }
            pub fn nosniff<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.nosniff = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for nosniff: {e}"));
                self
            }
            pub fn preload<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.preload = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for preload: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSecurityHeaderValueStrictTransportSecurity>
            for super::ZonesSecurityHeaderValueStrictTransportSecurity
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSecurityHeaderValueStrictTransportSecurity,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                    include_subdomains: value.include_subdomains?,
                    max_age: value.max_age?,
                    nosniff: value.nosniff?,
                    preload: value.preload?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSecurityHeaderValueStrictTransportSecurity>
            for ZonesSecurityHeaderValueStrictTransportSecurity
        {
            fn from(value: super::ZonesSecurityHeaderValueStrictTransportSecurity) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                    include_subdomains: Ok(value.include_subdomains),
                    max_age: Ok(value.max_age),
                    nosniff: Ok(value.nosniff),
                    preload: Ok(value.preload),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSecurityLevel {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesSecurityLevelId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesSecurityLevelValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSecurityLevel {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesSecurityLevel {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSecurityLevelId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSecurityLevelValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSecurityLevel> for super::ZonesSecurityLevel {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSecurityLevel,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSecurityLevel> for ZonesSecurityLevel {
            fn from(value: super::ZonesSecurityLevel) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSecurityLevelId {
        #[serde(rename = "security_level")]
        SecurityLevel,
    }

    impl ::std::fmt::Display for ZonesSecurityLevelId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::SecurityLevel => f.write_str("security_level"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSecurityLevelId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "security_level" => Ok(Self::SecurityLevel),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSecurityLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSecurityLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSecurityLevelId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesServerSideExclude {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesServerSideExcludeId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesServerSideExcludeValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesServerSideExclude {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesServerSideExclude {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesServerSideExcludeId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesServerSideExcludeValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesServerSideExclude> for super::ZonesServerSideExclude {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesServerSideExclude,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesServerSideExclude> for ZonesServerSideExclude {
            fn from(value: super::ZonesServerSideExclude) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesServerSideExcludeId {
        #[serde(rename = "server_side_exclude")]
        ServerSideExclude,
    }

    impl ::std::fmt::Display for ZonesServerSideExcludeId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ServerSideExclude => f.write_str("server_side_exclude"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesServerSideExcludeId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "server_side_exclude" => Ok(Self::ServerSideExclude),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesServerSideExcludeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesServerSideExcludeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesServerSideExcludeId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`ZonesSetting`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/zones_0rtt"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_advanced_ddos"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_cache-rules_aegis"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_always_online"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-always_use_https"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zones_schemas-automatic_https_rewrites"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_brotli"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-browser_cache_ttl"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-browser_check"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-cache_level"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_challenge_ttl"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_china_network_enabled"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_content_converter"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_ciphers"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_cname_flattening"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_development_mode"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_early_hints"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-edge_cache_ttl"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-email_obfuscation"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_h2_prioritization"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_hotlink_protection"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_http2"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_http3"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_image_resizing"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-ip_geolocation"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_ipv6"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_max_upload"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_min_tls_version"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-mirage"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_nel"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zones_schemas-opportunistic_encryption"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_opportunistic_onion"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_orange_to_orange"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zones_schemas-origin_error_page_pass_thru"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zones_cache-rules_origin_h2_max_streams"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zones_cache-rules_origin_max_http_version"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-polish"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_prefetch_preload"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_privacy_pass"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_proxy_read_timeout"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_pseudo_ipv4"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_replace_insecure_js"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-response_buffering"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-rocket_loader"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zones_schemas-automatic_platform_optimization"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_security_header"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-security_level"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_server_side_exclude"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_sha1_support"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zones_schemas-sort_query_string_for_cache"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-ssl"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_ssl_recommender"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_tls_1_2_only"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_tls_1_3"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_tls_client_auth"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_transformations"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/zones_transformations_allowed_origins"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-true_client_ip_header"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_schemas-waf"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_webp"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/zones_websockets"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ZonesSetting {
        Zones0rtt(Zones0rtt),
        ZonesAdvancedDdos(ZonesAdvancedDdos),
        ZonesCacheRulesAegis(ZonesCacheRulesAegis),
        ZonesAlwaysOnline(ZonesAlwaysOnline),
        ZonesSchemasAlwaysUseHttps(ZonesSchemasAlwaysUseHttps),
        ZonesSchemasAutomaticHttpsRewrites(ZonesSchemasAutomaticHttpsRewrites),
        ZonesBrotli(ZonesBrotli),
        ZonesSchemasBrowserCacheTtl(ZonesSchemasBrowserCacheTtl),
        ZonesSchemasBrowserCheck(ZonesSchemasBrowserCheck),
        ZonesSchemasCacheLevel(ZonesSchemasCacheLevel),
        ZonesChallengeTtl(ZonesChallengeTtl),
        ZonesChinaNetworkEnabled(ZonesChinaNetworkEnabled),
        ZonesContentConverter(ZonesContentConverter),
        ZonesCiphers(ZonesCiphers),
        ZonesCnameFlattening(ZonesCnameFlattening),
        ZonesDevelopmentMode(ZonesDevelopmentMode),
        ZonesEarlyHints(ZonesEarlyHints),
        ZonesSchemasEdgeCacheTtl(ZonesSchemasEdgeCacheTtl),
        ZonesSchemasEmailObfuscation(ZonesSchemasEmailObfuscation),
        ZonesH2Prioritization(ZonesH2Prioritization),
        ZonesHotlinkProtection(ZonesHotlinkProtection),
        ZonesHttp2(ZonesHttp2),
        ZonesHttp3(ZonesHttp3),
        ZonesImageResizing(ZonesImageResizing),
        ZonesSchemasIpGeolocation(ZonesSchemasIpGeolocation),
        ZonesIpv6(ZonesIpv6),
        ZonesMaxUpload(ZonesMaxUpload),
        ZonesMinTlsVersion(ZonesMinTlsVersion),
        ZonesSchemasMirage(ZonesSchemasMirage),
        ZonesNel(ZonesNel),
        ZonesSchemasOpportunisticEncryption(ZonesSchemasOpportunisticEncryption),
        ZonesOpportunisticOnion(ZonesOpportunisticOnion),
        ZonesOrangeToOrange(ZonesOrangeToOrange),
        ZonesSchemasOriginErrorPagePassThru(ZonesSchemasOriginErrorPagePassThru),
        ZonesCacheRulesOriginH2MaxStreams(ZonesCacheRulesOriginH2MaxStreams),
        ZonesCacheRulesOriginMaxHttpVersion(ZonesCacheRulesOriginMaxHttpVersion),
        ZonesSchemasPolish(ZonesSchemasPolish),
        ZonesPrefetchPreload(ZonesPrefetchPreload),
        ZonesPrivacyPass(ZonesPrivacyPass),
        ZonesProxyReadTimeout(ZonesProxyReadTimeout),
        ZonesPseudoIpv4(ZonesPseudoIpv4),
        ZonesReplaceInsecureJs(ZonesReplaceInsecureJs),
        ZonesSchemasResponseBuffering(ZonesSchemasResponseBuffering),
        ZonesSchemasRocketLoader(ZonesSchemasRocketLoader),
        ZonesSchemasAutomaticPlatformOptimization(ZonesSchemasAutomaticPlatformOptimization),
        ZonesSecurityHeader(ZonesSecurityHeader),
        ZonesSchemasSecurityLevel(ZonesSchemasSecurityLevel),
        ZonesServerSideExclude(ZonesServerSideExclude),
        ZonesSha1Support(ZonesSha1Support),
        ZonesSchemasSortQueryStringForCache(ZonesSchemasSortQueryStringForCache),
        ZonesSchemasSsl(ZonesSchemasSsl),
        ZonesSslRecommender(ZonesSslRecommender),
        ZonesTls12Only(ZonesTls12Only),
        ZonesTls13(ZonesTls13),
        ZonesTlsClientAuth(ZonesTlsClientAuth),
        ZonesTransformations(ZonesTransformations),
        ZonesTransformationsAllowedOrigins(ZonesTransformationsAllowedOrigins),
        ZonesSchemasTrueClientIpHeader(ZonesSchemasTrueClientIpHeader),
        ZonesSchemasWaf(ZonesSchemasWaf),
        ZonesWebp(ZonesWebp),
        ZonesWebsockets(ZonesWebsockets),
    }

    impl ::std::convert::From<Zones0rtt> for ZonesSetting {
        fn from(value: Zones0rtt) -> Self {
            Self::Zones0rtt(value)
        }
    }

    impl ::std::convert::From<ZonesAdvancedDdos> for ZonesSetting {
        fn from(value: ZonesAdvancedDdos) -> Self {
            Self::ZonesAdvancedDdos(value)
        }
    }

    impl ::std::convert::From<ZonesCacheRulesAegis> for ZonesSetting {
        fn from(value: ZonesCacheRulesAegis) -> Self {
            Self::ZonesCacheRulesAegis(value)
        }
    }

    impl ::std::convert::From<ZonesAlwaysOnline> for ZonesSetting {
        fn from(value: ZonesAlwaysOnline) -> Self {
            Self::ZonesAlwaysOnline(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasAlwaysUseHttps> for ZonesSetting {
        fn from(value: ZonesSchemasAlwaysUseHttps) -> Self {
            Self::ZonesSchemasAlwaysUseHttps(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasAutomaticHttpsRewrites> for ZonesSetting {
        fn from(value: ZonesSchemasAutomaticHttpsRewrites) -> Self {
            Self::ZonesSchemasAutomaticHttpsRewrites(value)
        }
    }

    impl ::std::convert::From<ZonesBrotli> for ZonesSetting {
        fn from(value: ZonesBrotli) -> Self {
            Self::ZonesBrotli(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasBrowserCacheTtl> for ZonesSetting {
        fn from(value: ZonesSchemasBrowserCacheTtl) -> Self {
            Self::ZonesSchemasBrowserCacheTtl(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasBrowserCheck> for ZonesSetting {
        fn from(value: ZonesSchemasBrowserCheck) -> Self {
            Self::ZonesSchemasBrowserCheck(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasCacheLevel> for ZonesSetting {
        fn from(value: ZonesSchemasCacheLevel) -> Self {
            Self::ZonesSchemasCacheLevel(value)
        }
    }

    impl ::std::convert::From<ZonesChallengeTtl> for ZonesSetting {
        fn from(value: ZonesChallengeTtl) -> Self {
            Self::ZonesChallengeTtl(value)
        }
    }

    impl ::std::convert::From<ZonesChinaNetworkEnabled> for ZonesSetting {
        fn from(value: ZonesChinaNetworkEnabled) -> Self {
            Self::ZonesChinaNetworkEnabled(value)
        }
    }

    impl ::std::convert::From<ZonesContentConverter> for ZonesSetting {
        fn from(value: ZonesContentConverter) -> Self {
            Self::ZonesContentConverter(value)
        }
    }

    impl ::std::convert::From<ZonesCiphers> for ZonesSetting {
        fn from(value: ZonesCiphers) -> Self {
            Self::ZonesCiphers(value)
        }
    }

    impl ::std::convert::From<ZonesCnameFlattening> for ZonesSetting {
        fn from(value: ZonesCnameFlattening) -> Self {
            Self::ZonesCnameFlattening(value)
        }
    }

    impl ::std::convert::From<ZonesDevelopmentMode> for ZonesSetting {
        fn from(value: ZonesDevelopmentMode) -> Self {
            Self::ZonesDevelopmentMode(value)
        }
    }

    impl ::std::convert::From<ZonesEarlyHints> for ZonesSetting {
        fn from(value: ZonesEarlyHints) -> Self {
            Self::ZonesEarlyHints(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasEdgeCacheTtl> for ZonesSetting {
        fn from(value: ZonesSchemasEdgeCacheTtl) -> Self {
            Self::ZonesSchemasEdgeCacheTtl(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasEmailObfuscation> for ZonesSetting {
        fn from(value: ZonesSchemasEmailObfuscation) -> Self {
            Self::ZonesSchemasEmailObfuscation(value)
        }
    }

    impl ::std::convert::From<ZonesH2Prioritization> for ZonesSetting {
        fn from(value: ZonesH2Prioritization) -> Self {
            Self::ZonesH2Prioritization(value)
        }
    }

    impl ::std::convert::From<ZonesHotlinkProtection> for ZonesSetting {
        fn from(value: ZonesHotlinkProtection) -> Self {
            Self::ZonesHotlinkProtection(value)
        }
    }

    impl ::std::convert::From<ZonesHttp2> for ZonesSetting {
        fn from(value: ZonesHttp2) -> Self {
            Self::ZonesHttp2(value)
        }
    }

    impl ::std::convert::From<ZonesHttp3> for ZonesSetting {
        fn from(value: ZonesHttp3) -> Self {
            Self::ZonesHttp3(value)
        }
    }

    impl ::std::convert::From<ZonesImageResizing> for ZonesSetting {
        fn from(value: ZonesImageResizing) -> Self {
            Self::ZonesImageResizing(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasIpGeolocation> for ZonesSetting {
        fn from(value: ZonesSchemasIpGeolocation) -> Self {
            Self::ZonesSchemasIpGeolocation(value)
        }
    }

    impl ::std::convert::From<ZonesIpv6> for ZonesSetting {
        fn from(value: ZonesIpv6) -> Self {
            Self::ZonesIpv6(value)
        }
    }

    impl ::std::convert::From<ZonesMaxUpload> for ZonesSetting {
        fn from(value: ZonesMaxUpload) -> Self {
            Self::ZonesMaxUpload(value)
        }
    }

    impl ::std::convert::From<ZonesMinTlsVersion> for ZonesSetting {
        fn from(value: ZonesMinTlsVersion) -> Self {
            Self::ZonesMinTlsVersion(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasMirage> for ZonesSetting {
        fn from(value: ZonesSchemasMirage) -> Self {
            Self::ZonesSchemasMirage(value)
        }
    }

    impl ::std::convert::From<ZonesNel> for ZonesSetting {
        fn from(value: ZonesNel) -> Self {
            Self::ZonesNel(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasOpportunisticEncryption> for ZonesSetting {
        fn from(value: ZonesSchemasOpportunisticEncryption) -> Self {
            Self::ZonesSchemasOpportunisticEncryption(value)
        }
    }

    impl ::std::convert::From<ZonesOpportunisticOnion> for ZonesSetting {
        fn from(value: ZonesOpportunisticOnion) -> Self {
            Self::ZonesOpportunisticOnion(value)
        }
    }

    impl ::std::convert::From<ZonesOrangeToOrange> for ZonesSetting {
        fn from(value: ZonesOrangeToOrange) -> Self {
            Self::ZonesOrangeToOrange(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasOriginErrorPagePassThru> for ZonesSetting {
        fn from(value: ZonesSchemasOriginErrorPagePassThru) -> Self {
            Self::ZonesSchemasOriginErrorPagePassThru(value)
        }
    }

    impl ::std::convert::From<ZonesCacheRulesOriginH2MaxStreams> for ZonesSetting {
        fn from(value: ZonesCacheRulesOriginH2MaxStreams) -> Self {
            Self::ZonesCacheRulesOriginH2MaxStreams(value)
        }
    }

    impl ::std::convert::From<ZonesCacheRulesOriginMaxHttpVersion> for ZonesSetting {
        fn from(value: ZonesCacheRulesOriginMaxHttpVersion) -> Self {
            Self::ZonesCacheRulesOriginMaxHttpVersion(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasPolish> for ZonesSetting {
        fn from(value: ZonesSchemasPolish) -> Self {
            Self::ZonesSchemasPolish(value)
        }
    }

    impl ::std::convert::From<ZonesPrefetchPreload> for ZonesSetting {
        fn from(value: ZonesPrefetchPreload) -> Self {
            Self::ZonesPrefetchPreload(value)
        }
    }

    impl ::std::convert::From<ZonesPrivacyPass> for ZonesSetting {
        fn from(value: ZonesPrivacyPass) -> Self {
            Self::ZonesPrivacyPass(value)
        }
    }

    impl ::std::convert::From<ZonesProxyReadTimeout> for ZonesSetting {
        fn from(value: ZonesProxyReadTimeout) -> Self {
            Self::ZonesProxyReadTimeout(value)
        }
    }

    impl ::std::convert::From<ZonesPseudoIpv4> for ZonesSetting {
        fn from(value: ZonesPseudoIpv4) -> Self {
            Self::ZonesPseudoIpv4(value)
        }
    }

    impl ::std::convert::From<ZonesReplaceInsecureJs> for ZonesSetting {
        fn from(value: ZonesReplaceInsecureJs) -> Self {
            Self::ZonesReplaceInsecureJs(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasResponseBuffering> for ZonesSetting {
        fn from(value: ZonesSchemasResponseBuffering) -> Self {
            Self::ZonesSchemasResponseBuffering(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasRocketLoader> for ZonesSetting {
        fn from(value: ZonesSchemasRocketLoader) -> Self {
            Self::ZonesSchemasRocketLoader(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasAutomaticPlatformOptimization> for ZonesSetting {
        fn from(value: ZonesSchemasAutomaticPlatformOptimization) -> Self {
            Self::ZonesSchemasAutomaticPlatformOptimization(value)
        }
    }

    impl ::std::convert::From<ZonesSecurityHeader> for ZonesSetting {
        fn from(value: ZonesSecurityHeader) -> Self {
            Self::ZonesSecurityHeader(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasSecurityLevel> for ZonesSetting {
        fn from(value: ZonesSchemasSecurityLevel) -> Self {
            Self::ZonesSchemasSecurityLevel(value)
        }
    }

    impl ::std::convert::From<ZonesServerSideExclude> for ZonesSetting {
        fn from(value: ZonesServerSideExclude) -> Self {
            Self::ZonesServerSideExclude(value)
        }
    }

    impl ::std::convert::From<ZonesSha1Support> for ZonesSetting {
        fn from(value: ZonesSha1Support) -> Self {
            Self::ZonesSha1Support(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasSortQueryStringForCache> for ZonesSetting {
        fn from(value: ZonesSchemasSortQueryStringForCache) -> Self {
            Self::ZonesSchemasSortQueryStringForCache(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasSsl> for ZonesSetting {
        fn from(value: ZonesSchemasSsl) -> Self {
            Self::ZonesSchemasSsl(value)
        }
    }

    impl ::std::convert::From<ZonesSslRecommender> for ZonesSetting {
        fn from(value: ZonesSslRecommender) -> Self {
            Self::ZonesSslRecommender(value)
        }
    }

    impl ::std::convert::From<ZonesTls12Only> for ZonesSetting {
        fn from(value: ZonesTls12Only) -> Self {
            Self::ZonesTls12Only(value)
        }
    }

    impl ::std::convert::From<ZonesTls13> for ZonesSetting {
        fn from(value: ZonesTls13) -> Self {
            Self::ZonesTls13(value)
        }
    }

    impl ::std::convert::From<ZonesTlsClientAuth> for ZonesSetting {
        fn from(value: ZonesTlsClientAuth) -> Self {
            Self::ZonesTlsClientAuth(value)
        }
    }

    impl ::std::convert::From<ZonesTransformations> for ZonesSetting {
        fn from(value: ZonesTransformations) -> Self {
            Self::ZonesTransformations(value)
        }
    }

    impl ::std::convert::From<ZonesTransformationsAllowedOrigins> for ZonesSetting {
        fn from(value: ZonesTransformationsAllowedOrigins) -> Self {
            Self::ZonesTransformationsAllowedOrigins(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasTrueClientIpHeader> for ZonesSetting {
        fn from(value: ZonesSchemasTrueClientIpHeader) -> Self {
            Self::ZonesSchemasTrueClientIpHeader(value)
        }
    }

    impl ::std::convert::From<ZonesSchemasWaf> for ZonesSetting {
        fn from(value: ZonesSchemasWaf) -> Self {
            Self::ZonesSchemasWaf(value)
        }
    }

    impl ::std::convert::From<ZonesWebp> for ZonesSetting {
        fn from(value: ZonesWebp) -> Self {
            Self::ZonesWebp(value)
        }
    }

    impl ::std::convert::From<ZonesWebsockets> for ZonesSetting {
        fn from(value: ZonesWebsockets) -> Self {
            Self::ZonesWebsockets(value)
        }
    }

    ///`ZonesSettingReadonly`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "boolean",
    ///  "enum": [
    ///    false
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesSettingReadonly(pub bool);

    impl ::std::ops::Deref for ZonesSettingReadonly {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesSettingReadonly> for bool {
        fn from(value: ZonesSettingReadonly) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ZonesSettingReadonly {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZonesSettingReadonly {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSettingReadonly {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZonesSettingReadonly {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesSettingReadonly {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ZonesSettingWritable`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "boolean",
    ///  "enum": [
    ///    true
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesSettingWritable(pub bool);

    impl ::std::ops::Deref for ZonesSettingWritable {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesSettingWritable> for bool {
        fn from(value: ZonesSettingWritable) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ZonesSettingWritable {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZonesSettingWritable {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSettingWritable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZonesSettingWritable {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesSettingWritable {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Settings available for the zone.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Settings available for the zone.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesSettings(
        pub ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
    );

    impl ::std::ops::Deref for ZonesSettings {
        type Target =
            ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>;
        fn deref(
            &self,
        ) -> &::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>
        {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesSettings>
        for ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    {
        fn from(value: ZonesSettings) -> Self {
            value.0
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSettingsApiComponentsSchemasApiResponseCommon {
            errors: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSettingsApiComponentsSchemasApiResponseCommon {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesSettingsApiComponentsSchemasApiResponseCommon {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSettingsApiComponentsSchemasApiResponseCommon>
            for super::ZonesSettingsApiComponentsSchemasApiResponseCommon
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSettingsApiComponentsSchemasApiResponseCommon,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSettingsApiComponentsSchemasApiResponseCommon>
            for ZonesSettingsApiComponentsSchemasApiResponseCommon
        {
            fn from(value: super::ZonesSettingsApiComponentsSchemasApiResponseCommon) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesSha1Support {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesSha1SupportId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesSha1SupportValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesSha1Support {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesSha1Support {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSha1SupportId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesSha1SupportValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSha1Support> for super::ZonesSha1Support {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSha1Support,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSha1Support> for ZonesSha1Support {
            fn from(value: super::ZonesSha1Support) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSha1SupportId {
        #[serde(rename = "sha1_support")]
        Sha1Support,
    }

    impl ::std::fmt::Display for ZonesSha1SupportId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Sha1Support => f.write_str("sha1_support"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSha1SupportId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "sha1_support" => Ok(Self::Sha1Support),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSha1SupportId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSha1SupportId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSha1SupportId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSortQueryStringForCache {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesSortQueryStringForCacheId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesSortQueryStringForCacheValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSortQueryStringForCache {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesSortQueryStringForCache {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSortQueryStringForCacheId>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSortQueryStringForCacheValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSortQueryStringForCache> for super::ZonesSortQueryStringForCache {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSortQueryStringForCache,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSortQueryStringForCache> for ZonesSortQueryStringForCache {
            fn from(value: super::ZonesSortQueryStringForCache) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSortQueryStringForCacheId {
        #[serde(rename = "sort_query_string_for_cache")]
        SortQueryStringForCache,
    }

    impl ::std::fmt::Display for ZonesSortQueryStringForCacheId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::SortQueryStringForCache => f.write_str("sort_query_string_for_cache"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSortQueryStringForCacheId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "sort_query_string_for_cache" => Ok(Self::SortQueryStringForCache),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSortQueryStringForCacheId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSortQueryStringForCacheId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSortQueryStringForCacheId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSsl {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesSslId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesSslValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSsl {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesSsl {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSslId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSslValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSsl> for super::ZonesSsl {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSsl,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSsl> for ZonesSsl {
            fn from(value: super::ZonesSsl) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesSslId {
        #[serde(rename = "ssl")]
        Ssl,
    }

    impl ::std::fmt::Display for ZonesSslId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Ssl => f.write_str("ssl"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesSslId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "ssl" => Ok(Self::Ssl),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSslId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesSslId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesSslId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesSslRecommender {
            enabled: ::std::result::Result<
                ::std::option::Option<super::ZonesSslRecommenderEnabled>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesSslRecommenderId>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesSslRecommender {
            fn default() -> Self {
                Self {
                    enabled: Ok(Default::default()),
                    id: Ok(Default::default()),
                }
            }
        }

        impl ZonesSslRecommender {
            pub fn enabled<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSslRecommenderEnabled>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.enabled = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for enabled: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSslRecommenderId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesSslRecommender> for super::ZonesSslRecommender {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesSslRecommender,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    enabled: value.enabled?,
                    id: value.id?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesSslRecommender> for ZonesSslRecommender {
            fn from(value: super::ZonesSslRecommender) -> Self {
                Self {
                    enabled: Ok(value.enabled),
                    id: Ok(value.id),
                }
            }
        }

    ///ssl-recommender enrollment setting.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "ssl-recommender enrollment setting.",
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesSslRecommenderEnabled(pub bool);

    impl ::std::ops::Deref for ZonesSslRecommenderEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesSslRecommenderEnabled> for bool {
        fn from(value: ZonesSslRecommenderEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ZonesSslRecommenderEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ZonesSslRecommenderEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesSslRecommenderEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ZonesSslRecommenderEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ZonesSslRecommenderEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesStringConstraint {
            operator:
                ::std::result::Result<super::ZonesStringConstraintOperator, ::std::string::String>,
            value: ::std::result::Result<::std::string::String, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesStringConstraint {
            fn default() -> Self {
                Self {
                    operator: Err("no value supplied for operator".to_string()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesStringConstraint {
            pub fn operator<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesStringConstraintOperator>,
                T::Error: ::std::fmt::Display,
            {
                self.operator = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for operator: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesStringConstraint> for super::ZonesStringConstraint {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesStringConstraint,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    operator: value.operator?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesStringConstraint> for ZonesStringConstraint {
            fn from(value: super::ZonesStringConstraint) -> Self {
                Self {
                    operator: Ok(value.operator),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesStringConstraintOperator {
        #[serde(rename = "matches")]
        Matches,
        #[serde(rename = "contains")]
        Contains,
        #[serde(rename = "equals")]
        Equals,
        #[serde(rename = "not_equal")]
        NotEqual,
        #[serde(rename = "not_contain")]
        NotContain,
    }

    impl ::std::fmt::Display for ZonesStringConstraintOperator {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Matches => f.write_str("matches"),
                Self::Contains => f.write_str("contains"),
                Self::Equals => f.write_str("equals"),
                Self::NotEqual => f.write_str("not_equal"),
                Self::NotContain => f.write_str("not_contain"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesStringConstraintOperator {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "matches" => Ok(Self::Matches),
                "contains" => Ok(Self::Contains),
                "equals" => Ok(Self::Equals),
                "not_equal" => Ok(Self::NotEqual),
                "not_contain" => Ok(Self::NotContain),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesStringConstraintOperator {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesStringConstraintOperator {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesStringConstraintOperator {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesTarget {
            constraint: ::std::result::Result<super::ZonesTargetConstraint, ::std::string::String>,
            target: ::std::result::Result<super::ZonesTargetTarget, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesTarget {
            fn default() -> Self {
                Self {
                    constraint: Err("no value supplied for constraint".to_string()),
                    target: Err("no value supplied for target".to_string()),
                }
            }
        }

        impl ZonesTarget {
            pub fn constraint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTargetConstraint>,
                T::Error: ::std::fmt::Display,
            {
                self.constraint = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for constraint: {e}"));
                self
            }
            pub fn target<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTargetTarget>,
                T::Error: ::std::fmt::Display,
            {
                self.target = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for target: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesTarget> for super::ZonesTarget {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesTarget,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    constraint: value.constraint?,
                    target: value.target?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesTarget> for ZonesTarget {
            fn from(value: super::ZonesTarget) -> Self {
                Self {
                    constraint: Ok(value.constraint),
                    target: Ok(value.target),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesTargetConstraint {
            operator:
                ::std::result::Result<super::ZonesTargetConstraintOperator, ::std::string::String>,
            value: ::std::result::Result<super::ZonesTargetConstraintValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesTargetConstraint {
            fn default() -> Self {
                Self {
                    operator: Err("no value supplied for operator".to_string()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesTargetConstraint {
            pub fn operator<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTargetConstraintOperator>,
                T::Error: ::std::fmt::Display,
            {
                self.operator = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for operator: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTargetConstraintValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesTargetConstraint> for super::ZonesTargetConstraint {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesTargetConstraint,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    operator: value.operator?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesTargetConstraint> for ZonesTargetConstraint {
            fn from(value: super::ZonesTargetConstraint) -> Self {
                Self {
                    operator: Ok(value.operator),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesTargetConstraintOperator {
        #[serde(rename = "matches")]
        Matches,
        #[serde(rename = "contains")]
        Contains,
        #[serde(rename = "equals")]
        Equals,
        #[serde(rename = "not_equal")]
        NotEqual,
        #[serde(rename = "not_contain")]
        NotContain,
    }

    impl ::std::fmt::Display for ZonesTargetConstraintOperator {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Matches => f.write_str("matches"),
                Self::Contains => f.write_str("contains"),
                Self::Equals => f.write_str("equals"),
                Self::NotEqual => f.write_str("not_equal"),
                Self::NotContain => f.write_str("not_contain"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesTargetConstraintOperator {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "matches" => Ok(Self::Matches),
                "contains" => Ok(Self::Contains),
                "equals" => Ok(Self::Equals),
                "not_equal" => Ok(Self::NotEqual),
                "not_contain" => Ok(Self::NotContain),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesTargetConstraintOperator {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesTargetConstraintOperator {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesTargetConstraintOperator {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`ZonesTargetConstraintValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "pattern":
    /// "^(https?://)?(([-a-zA-Z0-9*]*\\.)+[-a-zA-Z0-9]{2,20})(:
    /// (8080|8443|443|80))?(/[\\S]+)?$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesTargetConstraintValue(::std::string::String);

    impl ::std::ops::Deref for ZonesTargetConstraintValue {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesTargetConstraintValue> for ::std::string::String {
        fn from(value: ZonesTargetConstraintValue) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesTargetConstraintValue {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(
                || {
                    :: regress :: Regex :: new ("^(https?://)?(([-a-zA-Z0-9*]*\\.)+[-a-zA-Z0-9]{2,20})(:(8080|8443|443|80))?(/[\\S]+)?$") . unwrap ()
                },
            );
            if PATTERN.find(value).is_none() {
                return Err ("doesn't match pattern \"^(https?://)?(([-a-zA-Z0-9*]*\\.)+[-a-zA-Z0-9]{2,20})(:(8080|8443|443|80))?(/[\\S]+)?$\"" . into ()) ;
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesTargetConstraintValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesTargetConstraintValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesTargetConstraintValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesTargetConstraintValue {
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

    ///The rule targets to evaluate on each request.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The rule targets to evaluate on each request.",
    ///  "examples": [
    ///    [
    ///      {
    ///        "constraint": {
    ///          "operator": "matches",
    ///          "value": "*example.com/images/*"
    ///        },
    ///        "target": "url"
    ///      }
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/zones_target"
    ///  },
    ///  "x-stainless-skip": [
    ///    "terraform"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesTargets(pub ::std::vec::Vec<ZonesTarget>);

    impl ::std::ops::Deref for ZonesTargets {
        type Target = ::std::vec::Vec<ZonesTarget>;
        fn deref(&self) -> &::std::vec::Vec<ZonesTarget> {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesTargets> for ::std::vec::Vec<ZonesTarget> {
        fn from(value: ZonesTargets) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ZonesTarget>> for ZonesTargets {
        fn from(value: ::std::vec::Vec<ZonesTarget>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesTls12Only {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesTls12OnlyId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesTls12OnlyValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesTls12Only {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesTls12Only {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTls12OnlyId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTls12OnlyValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesTls12Only> for super::ZonesTls12Only {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesTls12Only,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesTls12Only> for ZonesTls12Only {
            fn from(value: super::ZonesTls12Only) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesTls12OnlyId {
        #[serde(rename = "tls_1_2_only")]
        Tls12Only,
    }

    impl ::std::fmt::Display for ZonesTls12OnlyId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Tls12Only => f.write_str("tls_1_2_only"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesTls12OnlyId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "tls_1_2_only" => Ok(Self::Tls12Only),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesTls12OnlyId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesTls12OnlyId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesTls12OnlyId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesTls13 {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesTls13Id, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesTls13Value, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesTls13 {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesTls13 {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTls13Id>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTls13Value>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesTls13> for super::ZonesTls13 {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesTls13,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesTls13> for ZonesTls13 {
            fn from(value: super::ZonesTls13) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesTls13Id {
        #[serde(rename = "tls_1_3")]
        Tls13,
    }

    impl ::std::fmt::Display for ZonesTls13Id {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Tls13 => f.write_str("tls_1_3"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesTls13Id {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "tls_1_3" => Ok(Self::Tls13),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesTls13Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesTls13Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesTls13Id {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesTlsClientAuth {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesTlsClientAuthId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesTlsClientAuthValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesTlsClientAuth {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesTlsClientAuth {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTlsClientAuthId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTlsClientAuthValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesTlsClientAuth> for super::ZonesTlsClientAuth {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesTlsClientAuth,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesTlsClientAuth> for ZonesTlsClientAuth {
            fn from(value: super::ZonesTlsClientAuth) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesTlsClientAuthId {
        #[serde(rename = "tls_client_auth")]
        TlsClientAuth,
    }

    impl ::std::fmt::Display for ZonesTlsClientAuthId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::TlsClientAuth => f.write_str("tls_client_auth"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesTlsClientAuthId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "tls_client_auth" => Ok(Self::TlsClientAuth),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesTlsClientAuthId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesTlsClientAuthId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesTlsClientAuthId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesTransformations {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesTransformationsId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesImageResizingValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesTransformations {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesTransformations {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTransformationsId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesImageResizingValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesTransformations> for super::ZonesTransformations {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesTransformations,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesTransformations> for ZonesTransformations {
            fn from(value: super::ZonesTransformations) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesTransformationsAllowedOrigins {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<
                super::ZonesTransformationsAllowedOriginsId,
                ::std::string::String,
            >,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                super::ZonesTransformationsAllowedOriginsValue,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesTransformationsAllowedOrigins {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesTransformationsAllowedOrigins {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTransformationsAllowedOriginsId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesTransformationsAllowedOriginsValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesTransformationsAllowedOrigins>
            for super::ZonesTransformationsAllowedOrigins
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesTransformationsAllowedOrigins,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesTransformationsAllowedOrigins>
            for ZonesTransformationsAllowedOrigins
        {
            fn from(value: super::ZonesTransformationsAllowedOrigins) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesTransformationsAllowedOriginsId {
        #[serde(rename = "transformations_allowed_origins")]
        TransformationsAllowedOrigins,
    }

    impl ::std::fmt::Display for ZonesTransformationsAllowedOriginsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::TransformationsAllowedOrigins => {
                    f.write_str("transformations_allowed_origins")
                }
            }
        }
    }

    impl ::std::str::FromStr for ZonesTransformationsAllowedOriginsId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "transformations_allowed_origins" => Ok(Self::TransformationsAllowedOrigins),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesTransformationsAllowedOriginsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesTransformationsAllowedOriginsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesTransformationsAllowedOriginsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesTrueClientIpHeader {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesTrueClientIpHeaderId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesTrueClientIpHeaderValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesTrueClientIpHeader {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesTrueClientIpHeader {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesTrueClientIpHeaderId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesTrueClientIpHeaderValue>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesTrueClientIpHeader> for super::ZonesTrueClientIpHeader {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesTrueClientIpHeader,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesTrueClientIpHeader> for ZonesTrueClientIpHeader {
            fn from(value: super::ZonesTrueClientIpHeader) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesTrueClientIpHeaderId {
        #[serde(rename = "true_client_ip_header")]
        TrueClientIpHeader,
    }

    impl ::std::fmt::Display for ZonesTrueClientIpHeaderId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::TrueClientIpHeader => f.write_str("true_client_ip_header"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesTrueClientIpHeaderId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "true_client_ip_header" => Ok(Self::TrueClientIpHeader),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesTrueClientIpHeaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesTrueClientIpHeaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesTrueClientIpHeaderId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesUrlTarget {
            constraint: ::std::result::Result<
                ::std::option::Option<super::ZonesUrlTargetConstraint>,
                ::std::string::String,
            >,
            target: ::std::result::Result<
                ::std::option::Option<super::ZonesUrlTargetTarget>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesUrlTarget {
            fn default() -> Self {
                Self {
                    constraint: Ok(Default::default()),
                    target: Ok(Default::default()),
                }
            }
        }

        impl ZonesUrlTarget {
            pub fn constraint<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesUrlTargetConstraint>>,
                T::Error: ::std::fmt::Display,
            {
                self.constraint = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for constraint: {e}"));
                self
            }
            pub fn target<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesUrlTargetTarget>>,
                T::Error: ::std::fmt::Display,
            {
                self.target = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for target: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesUrlTarget> for super::ZonesUrlTarget {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesUrlTarget,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    constraint: value.constraint?,
                    target: value.target?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesUrlTarget> for ZonesUrlTarget {
            fn from(value: super::ZonesUrlTarget) -> Self {
                Self {
                    constraint: Ok(value.constraint),
                    target: Ok(value.target),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesUrlTargetConstraint {
            operator: ::std::result::Result<
                super::ZonesUrlTargetConstraintOperator,
                ::std::string::String,
            >,
            value:
                ::std::result::Result<super::ZonesUrlTargetConstraintValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesUrlTargetConstraint {
            fn default() -> Self {
                Self {
                    operator: Err("no value supplied for operator".to_string()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesUrlTargetConstraint {
            pub fn operator<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesUrlTargetConstraintOperator>,
                T::Error: ::std::fmt::Display,
            {
                self.operator = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for operator: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesUrlTargetConstraintValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesUrlTargetConstraint> for super::ZonesUrlTargetConstraint {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesUrlTargetConstraint,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    operator: value.operator?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesUrlTargetConstraint> for ZonesUrlTargetConstraint {
            fn from(value: super::ZonesUrlTargetConstraint) -> Self {
                Self {
                    operator: Ok(value.operator),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesUrlTargetConstraintOperator {
        #[serde(rename = "matches")]
        Matches,
        #[serde(rename = "contains")]
        Contains,
        #[serde(rename = "equals")]
        Equals,
        #[serde(rename = "not_equal")]
        NotEqual,
        #[serde(rename = "not_contain")]
        NotContain,
    }

    impl ::std::fmt::Display for ZonesUrlTargetConstraintOperator {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Matches => f.write_str("matches"),
                Self::Contains => f.write_str("contains"),
                Self::Equals => f.write_str("equals"),
                Self::NotEqual => f.write_str("not_equal"),
                Self::NotContain => f.write_str("not_contain"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesUrlTargetConstraintOperator {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "matches" => Ok(Self::Matches),
                "contains" => Ok(Self::Contains),
                "equals" => Ok(Self::Equals),
                "not_equal" => Ok(Self::NotEqual),
                "not_contain" => Ok(Self::NotContain),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesUrlTargetConstraintOperator {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesUrlTargetConstraintOperator {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesUrlTargetConstraintOperator {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`ZonesUrlTargetConstraintValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "pattern":
    /// "^(https?://)?(([-a-zA-Z0-9*]*\\.)+[-a-zA-Z0-9]{2,20})(:
    /// (8080|8443|443|80))?(/[\\S]+)?$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesUrlTargetConstraintValue(::std::string::String);

    impl ::std::ops::Deref for ZonesUrlTargetConstraintValue {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesUrlTargetConstraintValue> for ::std::string::String {
        fn from(value: ZonesUrlTargetConstraintValue) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesUrlTargetConstraintValue {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(
                || {
                    :: regress :: Regex :: new ("^(https?://)?(([-a-zA-Z0-9*]*\\.)+[-a-zA-Z0-9]{2,20})(:(8080|8443|443|80))?(/[\\S]+)?$") . unwrap ()
                },
            );
            if PATTERN.find(value).is_none() {
                return Err ("doesn't match pattern \"^(https?://)?(([-a-zA-Z0-9*]*\\.)+[-a-zA-Z0-9]{2,20})(:(8080|8443|443|80))?(/[\\S]+)?$\"" . into ()) ;
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesUrlTargetConstraintValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesUrlTargetConstraintValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesUrlTargetConstraintValue {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesUrlTargetConstraintValue {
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

    ///An array of domains used for custom name servers. This is only
    ///available for Business and Enterprise plans.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An array of domains used for custom name servers. This
    /// is only\navailable for Business and Enterprise plans.",
    ///  "examples": [
    ///    [
    ///      "ns1.example.com",
    ///      "ns2.example.com"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string",
    ///    "format": "hostname",
    ///    "maxLength": 253
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesVanityNameServers(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for ZonesVanityNameServers {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesVanityNameServers> for ::std::vec::Vec<::std::string::String> {
        fn from(value: ZonesVanityNameServers) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for ZonesVanityNameServers {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesWaf {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesWafId>,
                ::std::string::String,
            >,
            value: ::std::result::Result<
                ::std::option::Option<super::ZonesWafValue>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesWaf {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    value: Ok(Default::default()),
                }
            }
        }

        impl ZonesWaf {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesWafId>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesWafValue>>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesWaf> for super::ZonesWaf {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesWaf,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesWaf> for ZonesWaf {
            fn from(value: super::ZonesWaf) -> Self {
                Self {
                    id: Ok(value.id),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesWafId {
        #[serde(rename = "waf")]
        Waf,
    }

    impl ::std::fmt::Display for ZonesWafId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Waf => f.write_str("waf"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesWafId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "waf" => Ok(Self::Waf),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesWafId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesWafId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesWafId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesWebp {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesWebpId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesWebpValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesWebp {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesWebp {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesWebpId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesWebpValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesWebp> for super::ZonesWebp {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesWebp,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesWebp> for ZonesWebp {
            fn from(value: super::ZonesWebp) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesWebpId {
        #[serde(rename = "webp")]
        Webp,
    }

    impl ::std::fmt::Display for ZonesWebpId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Webp => f.write_str("webp"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesWebpId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "webp" => Ok(Self::Webp),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesWebpId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesWebpId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesWebpId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesWebsockets {
            editable: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            id: ::std::result::Result<super::ZonesWebsocketsId, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            value: ::std::result::Result<super::ZonesWebsocketsValue, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesWebsockets {
            fn default() -> Self {
                Self {
                    editable: Ok(Default::default()),
                    id: Err("no value supplied for id".to_string()),
                    modified_on: Ok(Default::default()),
                    value: Err("no value supplied for value".to_string()),
                }
            }
        }

        impl ZonesWebsockets {
            pub fn editable<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.editable = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for editable: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesWebsocketsId>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn value<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesWebsocketsValue>,
                T::Error: ::std::fmt::Display,
            {
                self.value = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for value: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesWebsockets> for super::ZonesWebsockets {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesWebsockets,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    editable: value.editable?,
                    id: value.id?,
                    modified_on: value.modified_on?,
                    value: value.value?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesWebsockets> for ZonesWebsockets {
            fn from(value: super::ZonesWebsockets) -> Self {
                Self {
                    editable: Ok(value.editable),
                    id: Ok(value.id),
                    modified_on: Ok(value.modified_on),
                    value: Ok(value.value),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesWebsocketsId {
        #[serde(rename = "websockets")]
        Websockets,
    }

    impl ::std::fmt::Display for ZonesWebsocketsId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Websockets => f.write_str("websockets"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesWebsocketsId {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "websockets" => Ok(Self::Websockets),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesWebsocketsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesWebsocketsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesWebsocketsId {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesZone {
            account: ::std::result::Result<super::ZonesZoneAccount, ::std::string::String>,
            activated_on: ::std::result::Result<
                ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                ::std::string::String,
            >,
            cname_suffix: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            created_on: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            development_mode: ::std::result::Result<f64, ::std::string::String>,
            id: ::std::result::Result<super::ZonesIdentifier, ::std::string::String>,
            meta: ::std::result::Result<super::ZonesZoneMeta, ::std::string::String>,
            modified_on: ::std::result::Result<
                ::chrono::DateTime<::chrono::offset::Utc>,
                ::std::string::String,
            >,
            name: ::std::result::Result<super::ZonesZoneName, ::std::string::String>,
            name_servers: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            original_dnshost: ::std::result::Result<
                ::std::option::Option<super::ZonesZoneOriginalDnshost>,
                ::std::string::String,
            >,
            original_name_servers: ::std::result::Result<
                ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                ::std::string::String,
            >,
            original_registrar: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            owner: ::std::result::Result<super::ZonesZoneOwner, ::std::string::String>,
            paused: ::std::result::Result<
                ::std::option::Option<super::ZonesPaused>,
                ::std::string::String,
            >,
            permissions: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            plan: ::std::result::Result<super::ZonesZonePlan, ::std::string::String>,
            status: ::std::result::Result<
                ::std::option::Option<super::ZonesZoneStatus>,
                ::std::string::String,
            >,
            tenant: ::std::result::Result<
                ::std::option::Option<super::ZonesZoneTenant>,
                ::std::string::String,
            >,
            tenant_unit: ::std::result::Result<
                ::std::option::Option<super::ZonesZoneTenantUnit>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<super::ZonesType>,
                ::std::string::String,
            >,
            vanity_name_servers: ::std::result::Result<
                ::std::vec::Vec<::std::string::String>,
                ::std::string::String,
            >,
            verification_key: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesZone {
            fn default() -> Self {
                Self {
                    account: Err("no value supplied for account".to_string()),
                    activated_on: Err("no value supplied for activated_on".to_string()),
                    cname_suffix: Ok(Default::default()),
                    created_on: Err("no value supplied for created_on".to_string()),
                    development_mode: Err("no value supplied for development_mode".to_string()),
                    id: Err("no value supplied for id".to_string()),
                    meta: Err("no value supplied for meta".to_string()),
                    modified_on: Err("no value supplied for modified_on".to_string()),
                    name: Err("no value supplied for name".to_string()),
                    name_servers: Err("no value supplied for name_servers".to_string()),
                    original_dnshost: Err("no value supplied for original_dnshost".to_string()),
                    original_name_servers: Err(
                        "no value supplied for original_name_servers".to_string()
                    ),
                    original_registrar: Err("no value supplied for original_registrar".to_string()),
                    owner: Err("no value supplied for owner".to_string()),
                    paused: Ok(Default::default()),
                    permissions: Ok(Default::default()),
                    plan: Err("no value supplied for plan".to_string()),
                    status: Ok(Default::default()),
                    tenant: Ok(Default::default()),
                    tenant_unit: Ok(Default::default()),
                    type_: Ok(Default::default()),
                    vanity_name_servers: Ok(Default::default()),
                    verification_key: Ok(Default::default()),
                }
            }
        }

        impl ZonesZone {
            pub fn account<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesZoneAccount>,
                T::Error: ::std::fmt::Display,
            {
                self.account = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for account: {e}"));
                self
            }
            pub fn activated_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.activated_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for activated_on: {e}"));
                self
            }
            pub fn cname_suffix<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.cname_suffix = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cname_suffix: {e}"));
                self
            }
            pub fn created_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.created_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for created_on: {e}"));
                self
            }
            pub fn development_mode<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<f64>,
                T::Error: ::std::fmt::Display,
            {
                self.development_mode = value.try_into().map_err(|e| {
                    format!("error converting supplied value for development_mode: {e}")
                });
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesIdentifier>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn meta<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesZoneMeta>,
                T::Error: ::std::fmt::Display,
            {
                self.meta = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for meta: {e}"));
                self
            }
            pub fn modified_on<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
                T::Error: ::std::fmt::Display,
            {
                self.modified_on = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for modified_on: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesZoneName>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn name_servers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name_servers = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name_servers: {e}"));
                self
            }
            pub fn original_dnshost<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesZoneOriginalDnshost>>,
                T::Error: ::std::fmt::Display,
            {
                self.original_dnshost = value.try_into().map_err(|e| {
                    format!("error converting supplied value for original_dnshost: {e}")
                });
                self
            }
            pub fn original_name_servers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<::std::vec::Vec<::std::string::String>>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.original_name_servers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for original_name_servers: {e}")
                });
                self
            }
            pub fn original_registrar<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.original_registrar = value.try_into().map_err(|e| {
                    format!("error converting supplied value for original_registrar: {e}")
                });
                self
            }
            pub fn owner<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesZoneOwner>,
                T::Error: ::std::fmt::Display,
            {
                self.owner = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for owner: {e}"));
                self
            }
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
            pub fn permissions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.permissions = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for permissions: {e}"));
                self
            }
            pub fn plan<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesZonePlan>,
                T::Error: ::std::fmt::Display,
            {
                self.plan = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for plan: {e}"));
                self
            }
            pub fn status<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesZoneStatus>>,
                T::Error: ::std::fmt::Display,
            {
                self.status = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for status: {e}"));
                self
            }
            pub fn tenant<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesZoneTenant>>,
                T::Error: ::std::fmt::Display,
            {
                self.tenant = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tenant: {e}"));
                self
            }
            pub fn tenant_unit<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesZoneTenantUnit>>,
                T::Error: ::std::fmt::Display,
            {
                self.tenant_unit = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for tenant_unit: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesType>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
            pub fn vanity_name_servers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.vanity_name_servers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for vanity_name_servers: {e}")
                });
                self
            }
            pub fn verification_key<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.verification_key = value.try_into().map_err(|e| {
                    format!("error converting supplied value for verification_key: {e}")
                });
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesZone> for super::ZonesZone {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesZone,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    account: value.account?,
                    activated_on: value.activated_on?,
                    cname_suffix: value.cname_suffix?,
                    created_on: value.created_on?,
                    development_mode: value.development_mode?,
                    id: value.id?,
                    meta: value.meta?,
                    modified_on: value.modified_on?,
                    name: value.name?,
                    name_servers: value.name_servers?,
                    original_dnshost: value.original_dnshost?,
                    original_name_servers: value.original_name_servers?,
                    original_registrar: value.original_registrar?,
                    owner: value.owner?,
                    paused: value.paused?,
                    permissions: value.permissions?,
                    plan: value.plan?,
                    status: value.status?,
                    tenant: value.tenant?,
                    tenant_unit: value.tenant_unit?,
                    type_: value.type_?,
                    vanity_name_servers: value.vanity_name_servers?,
                    verification_key: value.verification_key?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesZone> for ZonesZone {
            fn from(value: super::ZonesZone) -> Self {
                Self {
                    account: Ok(value.account),
                    activated_on: Ok(value.activated_on),
                    cname_suffix: Ok(value.cname_suffix),
                    created_on: Ok(value.created_on),
                    development_mode: Ok(value.development_mode),
                    id: Ok(value.id),
                    meta: Ok(value.meta),
                    modified_on: Ok(value.modified_on),
                    name: Ok(value.name),
                    name_servers: Ok(value.name_servers),
                    original_dnshost: Ok(value.original_dnshost),
                    original_name_servers: Ok(value.original_name_servers),
                    original_registrar: Ok(value.original_registrar),
                    owner: Ok(value.owner),
                    paused: Ok(value.paused),
                    permissions: Ok(value.permissions),
                    plan: Ok(value.plan),
                    status: Ok(value.status),
                    tenant: Ok(value.tenant),
                    tenant_unit: Ok(value.tenant_unit),
                    type_: Ok(value.type_),
                    vanity_name_servers: Ok(value.vanity_name_servers),
                    verification_key: Ok(value.verification_key),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesZoneAccount {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesIdentifier>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesZoneAccount {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl ZonesZoneAccount {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesZoneAccount> for super::ZonesZoneAccount {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesZoneAccount,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesZoneAccount> for ZonesZoneAccount {
            fn from(value: super::ZonesZoneAccount) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesZoneMeta {
            cdn_only: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            custom_certificate_quota:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            dns_only: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            foundation_dns:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            page_rule_quota:
                ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
            phishing_detected:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            step: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesZoneMeta {
            fn default() -> Self {
                Self {
                    cdn_only: Ok(Default::default()),
                    custom_certificate_quota: Ok(Default::default()),
                    dns_only: Ok(Default::default()),
                    foundation_dns: Ok(Default::default()),
                    page_rule_quota: Ok(Default::default()),
                    phishing_detected: Ok(Default::default()),
                    step: Ok(Default::default()),
                }
            }
        }

        impl ZonesZoneMeta {
            pub fn cdn_only<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.cdn_only = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for cdn_only: {e}"));
                self
            }
            pub fn custom_certificate_quota<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.custom_certificate_quota = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_certificate_quota: {e}")
                });
                self
            }
            pub fn dns_only<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.dns_only = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for dns_only: {e}"));
                self
            }
            pub fn foundation_dns<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.foundation_dns = value.try_into().map_err(|e| {
                    format!("error converting supplied value for foundation_dns: {e}")
                });
                self
            }
            pub fn page_rule_quota<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.page_rule_quota = value.try_into().map_err(|e| {
                    format!("error converting supplied value for page_rule_quota: {e}")
                });
                self
            }
            pub fn phishing_detected<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.phishing_detected = value.try_into().map_err(|e| {
                    format!("error converting supplied value for phishing_detected: {e}")
                });
                self
            }
            pub fn step<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<i64>>,
                T::Error: ::std::fmt::Display,
            {
                self.step = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for step: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesZoneMeta> for super::ZonesZoneMeta {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesZoneMeta,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    cdn_only: value.cdn_only?,
                    custom_certificate_quota: value.custom_certificate_quota?,
                    dns_only: value.dns_only?,
                    foundation_dns: value.foundation_dns?,
                    page_rule_quota: value.page_rule_quota?,
                    phishing_detected: value.phishing_detected?,
                    step: value.step?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesZoneMeta> for ZonesZoneMeta {
            fn from(value: super::ZonesZoneMeta) -> Self {
                Self {
                    cdn_only: Ok(value.cdn_only),
                    custom_certificate_quota: Ok(value.custom_certificate_quota),
                    dns_only: Ok(value.dns_only),
                    foundation_dns: Ok(value.foundation_dns),
                    page_rule_quota: Ok(value.page_rule_quota),
                    phishing_detected: Ok(value.phishing_detected),
                    step: Ok(value.step),
                }
            }
        }

    ///The domain name. Per [RFC 1035](https://datatracker.ietf.org/doc/html/rfc1035#section-2.3.4) the overall zone name can be up to 253 characters, with each segment ("label") not exceeding 63 characters.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The domain name. Per [RFC 1035](https://datatracker.ietf.org/doc/html/rfc1035#section-2.3.4) the overall zone name can be up to 253 characters, with each segment (\"label\") not exceeding 63 characters.",
    ///  "examples": [
    ///    "example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 253,
    ///  "pattern": "^([a-zA-Z0-9][\\-a-zA-Z0-9]*\\.)+[\\-a-zA-Z0-9]{2,20}$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesZoneName(::std::string::String);

    impl ::std::ops::Deref for ZonesZoneName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesZoneName> for ::std::string::String {
        fn from(value: ZonesZoneName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesZoneName {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() > 253usize {
                return Err("longer than 253 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^([a-zA-Z0-9][\\-a-zA-Z0-9]*\\.)+[\\-a-zA-Z0-9]{2,20}$")
                        .unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err ("doesn't match pattern \"^([a-zA-Z0-9][\\-a-zA-Z0-9]*\\.)+[\\-a-zA-Z0-9]{2,20}$\"" . into ()) ;
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesZoneName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesZoneName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesZoneName {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesZoneName {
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

    ///DNS host at the time of switching to Cloudflare.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "DNS host at the time of switching to Cloudflare.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "NameCheap"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 50
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ZonesZoneOriginalDnshost(::std::string::String);

    impl ::std::ops::Deref for ZonesZoneOriginalDnshost {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ZonesZoneOriginalDnshost> for ::std::string::String {
        fn from(value: ZonesZoneOriginalDnshost) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ZonesZoneOriginalDnshost {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            if value.chars().count() > 50usize {
                return Err("longer than 50 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesZoneOriginalDnshost {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesZoneOriginalDnshost {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesZoneOriginalDnshost {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ZonesZoneOriginalDnshost {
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

        #[derive(Clone, Debug)]
        pub struct ZonesZoneOwner {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesIdentifier>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            type_: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesZoneOwner {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                    type_: Ok(Default::default()),
                }
            }
        }

        impl ZonesZoneOwner {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn type_<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.type_ = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for type_: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesZoneOwner> for super::ZonesZoneOwner {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesZoneOwner,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                    type_: value.type_?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesZoneOwner> for ZonesZoneOwner {
            fn from(value: super::ZonesZoneOwner) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                    type_: Ok(value.type_),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesZonePlan {
            can_subscribe:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            currency: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            externally_managed:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            frequency: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesIdentifier>,
                ::std::string::String,
            >,
            is_subscribed:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            legacy_discount:
                ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
            legacy_id: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
            price: ::std::result::Result<::std::option::Option<f64>, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesZonePlan {
            fn default() -> Self {
                Self {
                    can_subscribe: Ok(Default::default()),
                    currency: Ok(Default::default()),
                    externally_managed: Ok(Default::default()),
                    frequency: Ok(Default::default()),
                    id: Ok(Default::default()),
                    is_subscribed: Ok(Default::default()),
                    legacy_discount: Ok(Default::default()),
                    legacy_id: Ok(Default::default()),
                    name: Ok(Default::default()),
                    price: Ok(Default::default()),
                }
            }
        }

        impl ZonesZonePlan {
            pub fn can_subscribe<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.can_subscribe = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for can_subscribe: {e}"));
                self
            }
            pub fn currency<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.currency = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for currency: {e}"));
                self
            }
            pub fn externally_managed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.externally_managed = value.try_into().map_err(|e| {
                    format!("error converting supplied value for externally_managed: {e}")
                });
                self
            }
            pub fn frequency<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.frequency = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for frequency: {e}"));
                self
            }
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn is_subscribed<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.is_subscribed = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for is_subscribed: {e}"));
                self
            }
            pub fn legacy_discount<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<bool>>,
                T::Error: ::std::fmt::Display,
            {
                self.legacy_discount = value.try_into().map_err(|e| {
                    format!("error converting supplied value for legacy_discount: {e}")
                });
                self
            }
            pub fn legacy_id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.legacy_id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for legacy_id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
            pub fn price<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<f64>>,
                T::Error: ::std::fmt::Display,
            {
                self.price = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for price: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesZonePlan> for super::ZonesZonePlan {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesZonePlan,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    can_subscribe: value.can_subscribe?,
                    currency: value.currency?,
                    externally_managed: value.externally_managed?,
                    frequency: value.frequency?,
                    id: value.id?,
                    is_subscribed: value.is_subscribed?,
                    legacy_discount: value.legacy_discount?,
                    legacy_id: value.legacy_id?,
                    name: value.name?,
                    price: value.price?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesZonePlan> for ZonesZonePlan {
            fn from(value: super::ZonesZonePlan) -> Self {
                Self {
                    can_subscribe: Ok(value.can_subscribe),
                    currency: Ok(value.currency),
                    externally_managed: Ok(value.externally_managed),
                    frequency: Ok(value.frequency),
                    id: Ok(value.id),
                    is_subscribed: Ok(value.is_subscribed),
                    legacy_discount: Ok(value.legacy_discount),
                    legacy_id: Ok(value.legacy_id),
                    name: Ok(value.name),
                    price: Ok(value.price),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesZoneSettingsResponseCollection {
            errors: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            messages: ::std::result::Result<super::ZonesMessages, ::std::string::String>,
            result: ::std::result::Result<
                ::std::vec::Vec<super::ZonesZoneSettingsResponseCollectionResultItem>,
                ::std::string::String,
            >,
            success: ::std::result::Result<bool, ::std::string::String>,
        }

        impl ::std::default::Default for ZonesZoneSettingsResponseCollection {
            fn default() -> Self {
                Self {
                    errors: Err("no value supplied for errors".to_string()),
                    messages: Err("no value supplied for messages".to_string()),
                    result: Ok(Default::default()),
                    success: Err("no value supplied for success".to_string()),
                }
            }
        }

        impl ZonesZoneSettingsResponseCollection {
            pub fn errors<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.errors = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for errors: {e}"));
                self
            }
            pub fn messages<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<super::ZonesMessages>,
                T::Error: ::std::fmt::Display,
            {
                self.messages = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for messages: {e}"));
                self
            }
            pub fn result<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::ZonesZoneSettingsResponseCollectionResultItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.result = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for result: {e}"));
                self
            }
            pub fn success<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<bool>,
                T::Error: ::std::fmt::Display,
            {
                self.success = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for success: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesZoneSettingsResponseCollection>
            for super::ZonesZoneSettingsResponseCollection
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesZoneSettingsResponseCollection,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    errors: value.errors?,
                    messages: value.messages?,
                    result: value.result?,
                    success: value.success?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesZoneSettingsResponseCollection>
            for ZonesZoneSettingsResponseCollection
        {
            fn from(value: super::ZonesZoneSettingsResponseCollection) -> Self {
                Self {
                    errors: Ok(value.errors),
                    messages: Ok(value.messages),
                    result: Ok(value.result),
                    success: Ok(value.success),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesZoneSettingsResponseCollectionResultItem {
            subtype_0: ::std::result::Result<
                ::std::option::Option<super::Zones0rtt>,
                ::std::string::String,
            >,
            subtype_1: ::std::result::Result<
                ::std::option::Option<super::ZonesAdvancedDdos>,
                ::std::string::String,
            >,
            subtype_2: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheRulesAegis>,
                ::std::string::String,
            >,
            subtype_3: ::std::result::Result<
                ::std::option::Option<super::ZonesAlwaysOnline>,
                ::std::string::String,
            >,
            subtype_4: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasAlwaysUseHttps>,
                ::std::string::String,
            >,
            subtype_5: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasAutomaticHttpsRewrites>,
                ::std::string::String,
            >,
            subtype_6: ::std::result::Result<
                ::std::option::Option<super::ZonesBrotli>,
                ::std::string::String,
            >,
            subtype_7: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasBrowserCacheTtl>,
                ::std::string::String,
            >,
            subtype_8: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasBrowserCheck>,
                ::std::string::String,
            >,
            subtype_9: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasCacheLevel>,
                ::std::string::String,
            >,
            subtype_10: ::std::result::Result<
                ::std::option::Option<super::ZonesChallengeTtl>,
                ::std::string::String,
            >,
            subtype_11: ::std::result::Result<
                ::std::option::Option<super::ZonesCiphers>,
                ::std::string::String,
            >,
            subtype_12: ::std::result::Result<
                ::std::option::Option<super::ZonesContentConverter>,
                ::std::string::String,
            >,
            subtype_13: ::std::result::Result<
                ::std::option::Option<super::ZonesCnameFlattening>,
                ::std::string::String,
            >,
            subtype_14: ::std::result::Result<
                ::std::option::Option<super::ZonesDevelopmentMode>,
                ::std::string::String,
            >,
            subtype_15: ::std::result::Result<
                ::std::option::Option<super::ZonesEarlyHints>,
                ::std::string::String,
            >,
            subtype_16: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasEdgeCacheTtl>,
                ::std::string::String,
            >,
            subtype_17: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasEmailObfuscation>,
                ::std::string::String,
            >,
            subtype_18: ::std::result::Result<
                ::std::option::Option<super::ZonesH2Prioritization>,
                ::std::string::String,
            >,
            subtype_19: ::std::result::Result<
                ::std::option::Option<super::ZonesHotlinkProtection>,
                ::std::string::String,
            >,
            subtype_20: ::std::result::Result<
                ::std::option::Option<super::ZonesHttp2>,
                ::std::string::String,
            >,
            subtype_21: ::std::result::Result<
                ::std::option::Option<super::ZonesHttp3>,
                ::std::string::String,
            >,
            subtype_22: ::std::result::Result<
                ::std::option::Option<super::ZonesImageResizing>,
                ::std::string::String,
            >,
            subtype_23: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasIpGeolocation>,
                ::std::string::String,
            >,
            subtype_24: ::std::result::Result<
                ::std::option::Option<super::ZonesIpv6>,
                ::std::string::String,
            >,
            subtype_25: ::std::result::Result<
                ::std::option::Option<super::ZonesMaxUpload>,
                ::std::string::String,
            >,
            subtype_26: ::std::result::Result<
                ::std::option::Option<super::ZonesMinTlsVersion>,
                ::std::string::String,
            >,
            subtype_27: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasMirage>,
                ::std::string::String,
            >,
            subtype_28: ::std::result::Result<
                ::std::option::Option<super::ZonesNel>,
                ::std::string::String,
            >,
            subtype_29: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasOpportunisticEncryption>,
                ::std::string::String,
            >,
            subtype_30: ::std::result::Result<
                ::std::option::Option<super::ZonesOpportunisticOnion>,
                ::std::string::String,
            >,
            subtype_31: ::std::result::Result<
                ::std::option::Option<super::ZonesOrangeToOrange>,
                ::std::string::String,
            >,
            subtype_32: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasOriginErrorPagePassThru>,
                ::std::string::String,
            >,
            subtype_33: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheRulesOriginH2MaxStreams>,
                ::std::string::String,
            >,
            subtype_34: ::std::result::Result<
                ::std::option::Option<super::ZonesCacheRulesOriginMaxHttpVersion>,
                ::std::string::String,
            >,
            subtype_35: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasPolish>,
                ::std::string::String,
            >,
            subtype_36: ::std::result::Result<
                ::std::option::Option<super::ZonesPrefetchPreload>,
                ::std::string::String,
            >,
            subtype_37: ::std::result::Result<
                ::std::option::Option<super::ZonesPrivacyPass>,
                ::std::string::String,
            >,
            subtype_38: ::std::result::Result<
                ::std::option::Option<super::ZonesProxyReadTimeout>,
                ::std::string::String,
            >,
            subtype_39: ::std::result::Result<
                ::std::option::Option<super::ZonesPseudoIpv4>,
                ::std::string::String,
            >,
            subtype_40: ::std::result::Result<
                ::std::option::Option<super::ZonesReplaceInsecureJs>,
                ::std::string::String,
            >,
            subtype_41: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasResponseBuffering>,
                ::std::string::String,
            >,
            subtype_42: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasRocketLoader>,
                ::std::string::String,
            >,
            subtype_43: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasAutomaticPlatformOptimization>,
                ::std::string::String,
            >,
            subtype_44: ::std::result::Result<
                ::std::option::Option<super::ZonesSecurityHeader>,
                ::std::string::String,
            >,
            subtype_45: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasSecurityLevel>,
                ::std::string::String,
            >,
            subtype_46: ::std::result::Result<
                ::std::option::Option<super::ZonesServerSideExclude>,
                ::std::string::String,
            >,
            subtype_47: ::std::result::Result<
                ::std::option::Option<super::ZonesSha1Support>,
                ::std::string::String,
            >,
            subtype_48: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasSortQueryStringForCache>,
                ::std::string::String,
            >,
            subtype_49: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasSsl>,
                ::std::string::String,
            >,
            subtype_50: ::std::result::Result<
                ::std::option::Option<super::ZonesSslRecommender>,
                ::std::string::String,
            >,
            subtype_51: ::std::result::Result<
                ::std::option::Option<super::ZonesTls12Only>,
                ::std::string::String,
            >,
            subtype_52: ::std::result::Result<
                ::std::option::Option<super::ZonesTls13>,
                ::std::string::String,
            >,
            subtype_53: ::std::result::Result<
                ::std::option::Option<super::ZonesTlsClientAuth>,
                ::std::string::String,
            >,
            subtype_54: ::std::result::Result<
                ::std::option::Option<super::ZonesTransformations>,
                ::std::string::String,
            >,
            subtype_55: ::std::result::Result<
                ::std::option::Option<super::ZonesTransformationsAllowedOrigins>,
                ::std::string::String,
            >,
            subtype_56: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasTrueClientIpHeader>,
                ::std::string::String,
            >,
            subtype_57: ::std::result::Result<
                ::std::option::Option<super::ZonesSchemasWaf>,
                ::std::string::String,
            >,
            subtype_58: ::std::result::Result<
                ::std::option::Option<super::ZonesWebp>,
                ::std::string::String,
            >,
            subtype_59: ::std::result::Result<
                ::std::option::Option<super::ZonesWebsockets>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesZoneSettingsResponseCollectionResultItem {
            fn default() -> Self {
                Self {
                    subtype_0: Ok(Default::default()),
                    subtype_1: Ok(Default::default()),
                    subtype_2: Ok(Default::default()),
                    subtype_3: Ok(Default::default()),
                    subtype_4: Ok(Default::default()),
                    subtype_5: Ok(Default::default()),
                    subtype_6: Ok(Default::default()),
                    subtype_7: Ok(Default::default()),
                    subtype_8: Ok(Default::default()),
                    subtype_9: Ok(Default::default()),
                    subtype_10: Ok(Default::default()),
                    subtype_11: Ok(Default::default()),
                    subtype_12: Ok(Default::default()),
                    subtype_13: Ok(Default::default()),
                    subtype_14: Ok(Default::default()),
                    subtype_15: Ok(Default::default()),
                    subtype_16: Ok(Default::default()),
                    subtype_17: Ok(Default::default()),
                    subtype_18: Ok(Default::default()),
                    subtype_19: Ok(Default::default()),
                    subtype_20: Ok(Default::default()),
                    subtype_21: Ok(Default::default()),
                    subtype_22: Ok(Default::default()),
                    subtype_23: Ok(Default::default()),
                    subtype_24: Ok(Default::default()),
                    subtype_25: Ok(Default::default()),
                    subtype_26: Ok(Default::default()),
                    subtype_27: Ok(Default::default()),
                    subtype_28: Ok(Default::default()),
                    subtype_29: Ok(Default::default()),
                    subtype_30: Ok(Default::default()),
                    subtype_31: Ok(Default::default()),
                    subtype_32: Ok(Default::default()),
                    subtype_33: Ok(Default::default()),
                    subtype_34: Ok(Default::default()),
                    subtype_35: Ok(Default::default()),
                    subtype_36: Ok(Default::default()),
                    subtype_37: Ok(Default::default()),
                    subtype_38: Ok(Default::default()),
                    subtype_39: Ok(Default::default()),
                    subtype_40: Ok(Default::default()),
                    subtype_41: Ok(Default::default()),
                    subtype_42: Ok(Default::default()),
                    subtype_43: Ok(Default::default()),
                    subtype_44: Ok(Default::default()),
                    subtype_45: Ok(Default::default()),
                    subtype_46: Ok(Default::default()),
                    subtype_47: Ok(Default::default()),
                    subtype_48: Ok(Default::default()),
                    subtype_49: Ok(Default::default()),
                    subtype_50: Ok(Default::default()),
                    subtype_51: Ok(Default::default()),
                    subtype_52: Ok(Default::default()),
                    subtype_53: Ok(Default::default()),
                    subtype_54: Ok(Default::default()),
                    subtype_55: Ok(Default::default()),
                    subtype_56: Ok(Default::default()),
                    subtype_57: Ok(Default::default()),
                    subtype_58: Ok(Default::default()),
                    subtype_59: Ok(Default::default()),
                }
            }
        }

        impl ZonesZoneSettingsResponseCollectionResultItem {
            pub fn subtype_0<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::Zones0rtt>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_0 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_0: {e}"));
                self
            }
            pub fn subtype_1<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesAdvancedDdos>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_1 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_1: {e}"));
                self
            }
            pub fn subtype_2<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCacheRulesAegis>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_2 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_2: {e}"));
                self
            }
            pub fn subtype_3<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesAlwaysOnline>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_3 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_3: {e}"));
                self
            }
            pub fn subtype_4<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasAlwaysUseHttps>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_4 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_4: {e}"));
                self
            }
            pub fn subtype_5<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasAutomaticHttpsRewrites>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_5 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_5: {e}"));
                self
            }
            pub fn subtype_6<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesBrotli>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_6 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_6: {e}"));
                self
            }
            pub fn subtype_7<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasBrowserCacheTtl>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_7 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_7: {e}"));
                self
            }
            pub fn subtype_8<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasBrowserCheck>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_8 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_8: {e}"));
                self
            }
            pub fn subtype_9<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasCacheLevel>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_9 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_9: {e}"));
                self
            }
            pub fn subtype_10<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesChallengeTtl>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_10 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_10: {e}"));
                self
            }
            pub fn subtype_11<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCiphers>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_11 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_11: {e}"));
                self
            }
            pub fn subtype_12<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesContentConverter>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_12 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_12: {e}"));
                self
            }
            pub fn subtype_13<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesCnameFlattening>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_13 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_13: {e}"));
                self
            }
            pub fn subtype_14<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesDevelopmentMode>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_14 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_14: {e}"));
                self
            }
            pub fn subtype_15<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesEarlyHints>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_15 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_15: {e}"));
                self
            }
            pub fn subtype_16<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasEdgeCacheTtl>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_16 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_16: {e}"));
                self
            }
            pub fn subtype_17<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasEmailObfuscation>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_17 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_17: {e}"));
                self
            }
            pub fn subtype_18<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesH2Prioritization>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_18 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_18: {e}"));
                self
            }
            pub fn subtype_19<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesHotlinkProtection>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_19 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_19: {e}"));
                self
            }
            pub fn subtype_20<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesHttp2>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_20 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_20: {e}"));
                self
            }
            pub fn subtype_21<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesHttp3>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_21 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_21: {e}"));
                self
            }
            pub fn subtype_22<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesImageResizing>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_22 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_22: {e}"));
                self
            }
            pub fn subtype_23<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasIpGeolocation>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_23 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_23: {e}"));
                self
            }
            pub fn subtype_24<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIpv6>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_24 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_24: {e}"));
                self
            }
            pub fn subtype_25<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesMaxUpload>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_25 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_25: {e}"));
                self
            }
            pub fn subtype_26<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesMinTlsVersion>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_26 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_26: {e}"));
                self
            }
            pub fn subtype_27<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasMirage>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_27 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_27: {e}"));
                self
            }
            pub fn subtype_28<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesNel>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_28 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_28: {e}"));
                self
            }
            pub fn subtype_29<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasOpportunisticEncryption>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_29 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_29: {e}"));
                self
            }
            pub fn subtype_30<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesOpportunisticOnion>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_30 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_30: {e}"));
                self
            }
            pub fn subtype_31<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesOrangeToOrange>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_31 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_31: {e}"));
                self
            }
            pub fn subtype_32<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasOriginErrorPagePassThru>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_32 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_32: {e}"));
                self
            }
            pub fn subtype_33<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheRulesOriginH2MaxStreams>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_33 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_33: {e}"));
                self
            }
            pub fn subtype_34<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesCacheRulesOriginMaxHttpVersion>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_34 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_34: {e}"));
                self
            }
            pub fn subtype_35<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasPolish>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_35 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_35: {e}"));
                self
            }
            pub fn subtype_36<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesPrefetchPreload>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_36 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_36: {e}"));
                self
            }
            pub fn subtype_37<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesPrivacyPass>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_37 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_37: {e}"));
                self
            }
            pub fn subtype_38<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesProxyReadTimeout>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_38 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_38: {e}"));
                self
            }
            pub fn subtype_39<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesPseudoIpv4>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_39 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_39: {e}"));
                self
            }
            pub fn subtype_40<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesReplaceInsecureJs>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_40 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_40: {e}"));
                self
            }
            pub fn subtype_41<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasResponseBuffering>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_41 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_41: {e}"));
                self
            }
            pub fn subtype_42<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasRocketLoader>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_42 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_42: {e}"));
                self
            }
            pub fn subtype_43<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasAutomaticPlatformOptimization>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_43 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_43: {e}"));
                self
            }
            pub fn subtype_44<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSecurityHeader>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_44 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_44: {e}"));
                self
            }
            pub fn subtype_45<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasSecurityLevel>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_45 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_45: {e}"));
                self
            }
            pub fn subtype_46<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesServerSideExclude>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_46 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_46: {e}"));
                self
            }
            pub fn subtype_47<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSha1Support>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_47 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_47: {e}"));
                self
            }
            pub fn subtype_48<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasSortQueryStringForCache>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_48 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_48: {e}"));
                self
            }
            pub fn subtype_49<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasSsl>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_49 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_49: {e}"));
                self
            }
            pub fn subtype_50<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSslRecommender>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_50 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_50: {e}"));
                self
            }
            pub fn subtype_51<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesTls12Only>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_51 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_51: {e}"));
                self
            }
            pub fn subtype_52<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesTls13>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_52 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_52: {e}"));
                self
            }
            pub fn subtype_53<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesTlsClientAuth>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_53 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_53: {e}"));
                self
            }
            pub fn subtype_54<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesTransformations>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_54 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_54: {e}"));
                self
            }
            pub fn subtype_55<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesTransformationsAllowedOrigins>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_55 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_55: {e}"));
                self
            }
            pub fn subtype_56<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::ZonesSchemasTrueClientIpHeader>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_56 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_56: {e}"));
                self
            }
            pub fn subtype_57<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesSchemasWaf>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_57 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_57: {e}"));
                self
            }
            pub fn subtype_58<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesWebp>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_58 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_58: {e}"));
                self
            }
            pub fn subtype_59<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesWebsockets>>,
                T::Error: ::std::fmt::Display,
            {
                self.subtype_59 = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for subtype_59: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesZoneSettingsResponseCollectionResultItem>
            for super::ZonesZoneSettingsResponseCollectionResultItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesZoneSettingsResponseCollectionResultItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    subtype_0: value.subtype_0?,
                    subtype_1: value.subtype_1?,
                    subtype_2: value.subtype_2?,
                    subtype_3: value.subtype_3?,
                    subtype_4: value.subtype_4?,
                    subtype_5: value.subtype_5?,
                    subtype_6: value.subtype_6?,
                    subtype_7: value.subtype_7?,
                    subtype_8: value.subtype_8?,
                    subtype_9: value.subtype_9?,
                    subtype_10: value.subtype_10?,
                    subtype_11: value.subtype_11?,
                    subtype_12: value.subtype_12?,
                    subtype_13: value.subtype_13?,
                    subtype_14: value.subtype_14?,
                    subtype_15: value.subtype_15?,
                    subtype_16: value.subtype_16?,
                    subtype_17: value.subtype_17?,
                    subtype_18: value.subtype_18?,
                    subtype_19: value.subtype_19?,
                    subtype_20: value.subtype_20?,
                    subtype_21: value.subtype_21?,
                    subtype_22: value.subtype_22?,
                    subtype_23: value.subtype_23?,
                    subtype_24: value.subtype_24?,
                    subtype_25: value.subtype_25?,
                    subtype_26: value.subtype_26?,
                    subtype_27: value.subtype_27?,
                    subtype_28: value.subtype_28?,
                    subtype_29: value.subtype_29?,
                    subtype_30: value.subtype_30?,
                    subtype_31: value.subtype_31?,
                    subtype_32: value.subtype_32?,
                    subtype_33: value.subtype_33?,
                    subtype_34: value.subtype_34?,
                    subtype_35: value.subtype_35?,
                    subtype_36: value.subtype_36?,
                    subtype_37: value.subtype_37?,
                    subtype_38: value.subtype_38?,
                    subtype_39: value.subtype_39?,
                    subtype_40: value.subtype_40?,
                    subtype_41: value.subtype_41?,
                    subtype_42: value.subtype_42?,
                    subtype_43: value.subtype_43?,
                    subtype_44: value.subtype_44?,
                    subtype_45: value.subtype_45?,
                    subtype_46: value.subtype_46?,
                    subtype_47: value.subtype_47?,
                    subtype_48: value.subtype_48?,
                    subtype_49: value.subtype_49?,
                    subtype_50: value.subtype_50?,
                    subtype_51: value.subtype_51?,
                    subtype_52: value.subtype_52?,
                    subtype_53: value.subtype_53?,
                    subtype_54: value.subtype_54?,
                    subtype_55: value.subtype_55?,
                    subtype_56: value.subtype_56?,
                    subtype_57: value.subtype_57?,
                    subtype_58: value.subtype_58?,
                    subtype_59: value.subtype_59?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesZoneSettingsResponseCollectionResultItem>
            for ZonesZoneSettingsResponseCollectionResultItem
        {
            fn from(value: super::ZonesZoneSettingsResponseCollectionResultItem) -> Self {
                Self {
                    subtype_0: Ok(value.subtype_0),
                    subtype_1: Ok(value.subtype_1),
                    subtype_2: Ok(value.subtype_2),
                    subtype_3: Ok(value.subtype_3),
                    subtype_4: Ok(value.subtype_4),
                    subtype_5: Ok(value.subtype_5),
                    subtype_6: Ok(value.subtype_6),
                    subtype_7: Ok(value.subtype_7),
                    subtype_8: Ok(value.subtype_8),
                    subtype_9: Ok(value.subtype_9),
                    subtype_10: Ok(value.subtype_10),
                    subtype_11: Ok(value.subtype_11),
                    subtype_12: Ok(value.subtype_12),
                    subtype_13: Ok(value.subtype_13),
                    subtype_14: Ok(value.subtype_14),
                    subtype_15: Ok(value.subtype_15),
                    subtype_16: Ok(value.subtype_16),
                    subtype_17: Ok(value.subtype_17),
                    subtype_18: Ok(value.subtype_18),
                    subtype_19: Ok(value.subtype_19),
                    subtype_20: Ok(value.subtype_20),
                    subtype_21: Ok(value.subtype_21),
                    subtype_22: Ok(value.subtype_22),
                    subtype_23: Ok(value.subtype_23),
                    subtype_24: Ok(value.subtype_24),
                    subtype_25: Ok(value.subtype_25),
                    subtype_26: Ok(value.subtype_26),
                    subtype_27: Ok(value.subtype_27),
                    subtype_28: Ok(value.subtype_28),
                    subtype_29: Ok(value.subtype_29),
                    subtype_30: Ok(value.subtype_30),
                    subtype_31: Ok(value.subtype_31),
                    subtype_32: Ok(value.subtype_32),
                    subtype_33: Ok(value.subtype_33),
                    subtype_34: Ok(value.subtype_34),
                    subtype_35: Ok(value.subtype_35),
                    subtype_36: Ok(value.subtype_36),
                    subtype_37: Ok(value.subtype_37),
                    subtype_38: Ok(value.subtype_38),
                    subtype_39: Ok(value.subtype_39),
                    subtype_40: Ok(value.subtype_40),
                    subtype_41: Ok(value.subtype_41),
                    subtype_42: Ok(value.subtype_42),
                    subtype_43: Ok(value.subtype_43),
                    subtype_44: Ok(value.subtype_44),
                    subtype_45: Ok(value.subtype_45),
                    subtype_46: Ok(value.subtype_46),
                    subtype_47: Ok(value.subtype_47),
                    subtype_48: Ok(value.subtype_48),
                    subtype_49: Ok(value.subtype_49),
                    subtype_50: Ok(value.subtype_50),
                    subtype_51: Ok(value.subtype_51),
                    subtype_52: Ok(value.subtype_52),
                    subtype_53: Ok(value.subtype_53),
                    subtype_54: Ok(value.subtype_54),
                    subtype_55: Ok(value.subtype_55),
                    subtype_56: Ok(value.subtype_56),
                    subtype_57: Ok(value.subtype_57),
                    subtype_58: Ok(value.subtype_58),
                    subtype_59: Ok(value.subtype_59),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum ZonesZoneStatus {
        #[serde(rename = "initializing")]
        Initializing,
        #[serde(rename = "pending")]
        Pending,
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "moved")]
        Moved,
    }

    impl ::std::fmt::Display for ZonesZoneStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Initializing => f.write_str("initializing"),
                Self::Pending => f.write_str("pending"),
                Self::Active => f.write_str("active"),
                Self::Moved => f.write_str("moved"),
            }
        }
    }

    impl ::std::str::FromStr for ZonesZoneStatus {
        type Err = crate::zones::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            match value {
                "initializing" => Ok(Self::Initializing),
                "pending" => Ok(Self::Pending),
                "active" => Ok(Self::Active),
                "moved" => Ok(Self::Moved),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ZonesZoneStatus {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ZonesZoneStatus {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ZonesZoneStatus {
        type Error = crate::zones::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::zones::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct ZonesZoneTenant {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesIdentifier>,
                ::std::string::String,
            >,
            name: ::std::result::Result<
                ::std::option::Option<::std::string::String>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesZoneTenant {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                    name: Ok(Default::default()),
                }
            }
        }

        impl ZonesZoneTenant {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
            pub fn name<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
                T::Error: ::std::fmt::Display,
            {
                self.name = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for name: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesZoneTenant> for super::ZonesZoneTenant {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesZoneTenant,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    id: value.id?,
                    name: value.name?,
                })
            }
        }

        impl ::std::convert::From<super::ZonesZoneTenant> for ZonesZoneTenant {
            fn from(value: super::ZonesZoneTenant) -> Self {
                Self {
                    id: Ok(value.id),
                    name: Ok(value.name),
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct ZonesZoneTenantUnit {
            id: ::std::result::Result<
                ::std::option::Option<super::ZonesIdentifier>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for ZonesZoneTenantUnit {
            fn default() -> Self {
                Self {
                    id: Ok(Default::default()),
                }
            }
        }

        impl ZonesZoneTenantUnit {
            pub fn id<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::option::Option<super::ZonesIdentifier>>,
                T::Error: ::std::fmt::Display,
            {
                self.id = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for id: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<ZonesZoneTenantUnit> for super::ZonesZoneTenantUnit {
            type Error = super::error::ConversionError;
            fn try_from(
                value: ZonesZoneTenantUnit,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self { id: value.id? })
            }
        }

        impl ::std::convert::From<super::ZonesZoneTenantUnit> for ZonesZoneTenantUnit {
            fn from(value: super::ZonesZoneTenantUnit) -> Self {
                Self { id: Ok(value.id) }
            }
        }
