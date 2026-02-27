use crate::health::types::*;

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
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct HealthchecksIdentifier(::std::string::String);

    impl ::std::ops::Deref for HealthchecksIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksIdentifier> for ::std::string::String {
        fn from(value: HealthchecksIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for HealthchecksIdentifier {
        type Err = crate::health::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::health::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for HealthchecksIdentifier {
        type Error = crate::health::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::health::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for HealthchecksIdentifier {
        type Error = crate::health::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::health::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for HealthchecksIdentifier {
        type Error = crate::health::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::health::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for HealthchecksIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::health::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`HealthchecksQueryHealthcheck`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "address",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "address": {
    ///      "$ref": "#/components/schemas/healthchecks_address"
    ///    },
    ///    "check_regions": {
    ///      "$ref": "#/components/schemas/healthchecks_check_regions"
    ///    },
    ///    "consecutive_fails": {
    ///      "$ref": "#/components/schemas/healthchecks_consecutive_fails"
    ///    },
    ///    "consecutive_successes": {
    ///      "$ref": "#/components/schemas/healthchecks_consecutive_successes"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/healthchecks_description"
    ///    },
    ///    "http_config": {
    ///      "$ref": "#/components/schemas/healthchecks_http_config"
    ///    },
    ///    "interval": {
    ///      "$ref": "#/components/schemas/healthchecks_interval"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/healthchecks_name"
    ///    },
    ///    "retries": {
    ///      "$ref": "#/components/schemas/healthchecks_retries"
    ///    },
    ///    "suspended": {
    ///      "$ref": "#/components/schemas/healthchecks_suspended"
    ///    },
    ///    "tcp_config": {
    ///      "$ref": "#/components/schemas/healthchecks_tcp_config"
    ///    },
    ///    "timeout": {
    ///      "$ref": "#/components/schemas/healthchecks_timeout"
    ///    },
    ///    "type": {
    ///      "$ref": "#/components/schemas/healthchecks_type"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksQueryHealthcheck {
        pub address: HealthchecksAddress,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub check_regions: ::std::option::Option<HealthchecksCheckRegions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consecutive_fails: ::std::option::Option<HealthchecksConsecutiveFails>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consecutive_successes: ::std::option::Option<HealthchecksConsecutiveSuccesses>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<HealthchecksDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub http_config: ::std::option::Option<HealthchecksHttpConfig>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub interval: ::std::option::Option<HealthchecksInterval>,
        pub name: HealthchecksName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retries: ::std::option::Option<HealthchecksRetries>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub suspended: ::std::option::Option<HealthchecksSuspended>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tcp_config: ::std::option::Option<HealthchecksTcpConfig>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub timeout: ::std::option::Option<HealthchecksTimeout>,
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<HealthchecksType>,
    }

    impl HealthchecksQueryHealthcheck {
        pub fn builder() -> crate::health::builder::HealthchecksQueryHealthcheck {
            Default::default()
        }
    }

mod preview;

pub use preview::*;
