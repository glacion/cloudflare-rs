use crate::zones::types::*;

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

    ///`ZonesMultipleSettings`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "anyOf": [
    ///      {
    ///        "$ref": "#/components/schemas/zones_0rtt"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_advanced_ddos"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_cache-rules_aegis"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_always_online"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-always_use_https"
    ///      },
    ///      {
    ///        "$ref":
    /// "#/components/schemas/zones_schemas-automatic_https_rewrites"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_brotli"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-browser_cache_ttl"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-browser_check"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-cache_level"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_challenge_ttl"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_china_network_enabled"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_content_converter"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_ciphers"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_cname_flattening"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_development_mode"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_early_hints"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-edge_cache_ttl"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-email_obfuscation"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_h2_prioritization"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_hotlink_protection"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_http2"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_http3"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-ip_geolocation"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_ipv6"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_max_upload"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_min_tls_version"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-mirage"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_nel"
    ///      },
    ///      {
    ///        "$ref":
    /// "#/components/schemas/zones_schemas-opportunistic_encryption"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_opportunistic_onion"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_orange_to_orange"
    ///      },
    ///      {
    ///        "$ref":
    /// "#/components/schemas/zones_schemas-origin_error_page_pass_thru"
    ///      },
    ///      {
    ///        "$ref":
    /// "#/components/schemas/zones_cache-rules_origin_h2_max_streams"
    ///      },
    ///      {
    ///        "$ref":
    /// "#/components/schemas/zones_cache-rules_origin_max_http_version"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-polish"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_prefetch_preload"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_privacy_pass"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_proxy_read_timeout"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_pseudo_ipv4"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_replace_insecure_js"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-response_buffering"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-rocket_loader"
    ///      },
    ///      {
    ///        "$ref":
    /// "#/components/schemas/zones_schemas-automatic_platform_optimization"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_security_header"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-security_level"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_server_side_exclude"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_sha1_support"
    ///      },
    ///      {
    ///        "$ref":
    /// "#/components/schemas/zones_schemas-sort_query_string_for_cache"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-ssl"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_ssl_recommender"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_tls_1_2_only"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_tls_1_3"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_tls_client_auth"
    ///      },
    ///      {
    ///        "$ref":
    /// "#/components/schemas/zones_schemas-true_client_ip_header"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_schemas-waf"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_webp"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/zones_websockets"
    ///      }
    ///    ]
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ZonesMultipleSettings(pub ::std::vec::Vec<ZonesMultipleSettingsItem>);

    impl ::std::ops::Deref for ZonesMultipleSettings {
        type Target = ::std::vec::Vec<ZonesMultipleSettingsItem>;
        fn deref(&self) -> &::std::vec::Vec<ZonesMultipleSettingsItem> {
            &self.0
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

mod aegis;
mod by;
mod fonts;
mod speed_brain;

pub use aegis::*;
pub use by::*;
pub use fonts::*;
pub use speed_brain::*;
