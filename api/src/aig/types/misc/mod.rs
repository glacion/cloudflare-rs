use crate::aig::types::*;

    ///`AigConfigCreateDatasetBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enable",
    ///    "filters",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "enable": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "filters": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "key",
    ///          "operator",
    ///          "value"
    ///        ],
    ///        "properties": {
    ///          "key": {
    ///            "type": "string",
    ///            "enum": [
    ///              "created_at",
    ///              "request_content_type",
    ///              "response_content_type",
    ///              "success",
    ///              "cached",
    ///              "provider",
    ///              "model",
    ///              "cost",
    ///              "tokens",
    ///              "tokens_in",
    ///              "tokens_out",
    ///              "duration",
    ///              "feedback"
    ///            ],
    ///            "x-auditable": true
    ///          },
    ///          "operator": {
    ///            "type": "string",
    ///            "enum": [
    ///              "eq",
    ///              "contains",
    ///              "lt",
    ///              "gt"
    ///            ],
    ///            "x-auditable": true
    ///          },
    ///          "value": {
    ///            "type": "array",
    ///            "items": {
    ///              "anyOf": [
    ///                {
    ///                  "type": "string"
    ///                },
    ///                {
    ///                  "type": "number"
    ///                },
    ///                {
    ///                  "type": "boolean"
    ///                }
    ///              ]
    ///            },
    ///            "x-auditable": true
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "name": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigCreateDatasetBody {
        pub enable: bool,
        pub filters: ::std::vec::Vec<AigConfigCreateDatasetBodyFiltersItem>,
        pub name: ::std::string::String,
    }

    impl AigConfigCreateDatasetBody {
        pub fn builder() -> crate::aig::builder::AigConfigCreateDatasetBody {
            Default::default()
        }
    }

    ///`AigConfigCreateDatasetBodyFiltersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "operator",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string",
    ///      "enum": [
    ///        "created_at",
    ///        "request_content_type",
    ///        "response_content_type",
    ///        "success",
    ///        "cached",
    ///        "provider",
    ///        "model",
    ///        "cost",
    ///        "tokens",
    ///        "tokens_in",
    ///        "tokens_out",
    ///        "duration",
    ///        "feedback"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "operator": {
    ///      "type": "string",
    ///      "enum": [
    ///        "eq",
    ///        "contains",
    ///        "lt",
    ///        "gt"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "type": "array",
    ///      "items": {
    ///        "anyOf": [
    ///          {
    ///            "type": "string"
    ///          },
    ///          {
    ///            "type": "number"
    ///          },
    ///          {
    ///            "type": "boolean"
    ///          }
    ///        ]
    ///      },
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigCreateDatasetBodyFiltersItem {
        pub key: AigConfigCreateDatasetBodyFiltersItemKey,
        pub operator: AigConfigCreateDatasetBodyFiltersItemOperator,
        pub value: ::std::vec::Vec<AigConfigCreateDatasetBodyFiltersItemValueItem>,
    }

    impl AigConfigCreateDatasetBodyFiltersItem {
        pub fn builder() -> crate::aig::builder::AigConfigCreateDatasetBodyFiltersItem {
            Default::default()
        }
    }

    ///`AigConfigCreateDatasetBodyFiltersItemValueItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string"
    ///    },
    ///    {
    ///      "type": "number"
    ///    },
    ///    {
    ///      "type": "boolean"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AigConfigCreateDatasetBodyFiltersItemValueItem {
        String(::std::string::String),
        Number(f64),
        Boolean(bool),
    }

    impl ::std::fmt::Display for AigConfigCreateDatasetBodyFiltersItemValueItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Number(x) => x.fmt(f),
                Self::Boolean(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<f64> for AigConfigCreateDatasetBodyFiltersItemValueItem {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    impl ::std::convert::From<bool> for AigConfigCreateDatasetBodyFiltersItemValueItem {
        fn from(value: bool) -> Self {
            Self::Boolean(value)
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigCreateDatasetGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigCreateDatasetGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigCreateDatasetGatewayId> for ::std::string::String {
        fn from(value: AigConfigCreateDatasetGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigCreateDatasetGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigCreateDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigCreateDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigCreateDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigCreateDatasetGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigCreateEvaluationsBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "dataset_ids",
    ///    "evaluation_type_ids",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "dataset_ids": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      },
    ///      "maxItems": 5,
    ///      "minItems": 1
    ///    },
    ///    "evaluation_type_ids": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "name": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigCreateEvaluationsBody {
        pub dataset_ids: ::std::vec::Vec<::std::string::String>,
        pub evaluation_type_ids: ::std::vec::Vec<::std::string::String>,
        pub name: ::std::string::String,
    }

    impl AigConfigCreateEvaluationsBody {
        pub fn builder() -> crate::aig::builder::AigConfigCreateEvaluationsBody {
            Default::default()
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigCreateEvaluationsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigCreateEvaluationsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigCreateEvaluationsGatewayId> for ::std::string::String {
        fn from(value: AigConfigCreateEvaluationsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigCreateEvaluationsGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigCreateEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigCreateEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigCreateEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigCreateEvaluationsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigCreateGatewayBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "cache_invalidate_on_update",
    ///    "cache_ttl",
    ///    "collect_logs",
    ///    "id",
    ///    "rate_limiting_interval",
    ///    "rate_limiting_limit",
    ///    "rate_limiting_technique"
    ///  ],
    ///  "properties": {
    ///    "authentication": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "cache_invalidate_on_update": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "cache_ttl": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "collect_logs": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "id": {
    ///      "description": "gateway id",
    ///      "examples": [
    ///        "my-gateway"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 64,
    ///      "minLength": 1,
    ///      "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///      "x-auditable": true
    ///    },
    ///    "is_default": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "log_management": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "maximum": 10000000.0,
    ///      "minimum": 10000.0,
    ///      "x-auditable": true
    ///    },
    ///    "log_management_strategy": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        "STOP_INSERTING",
    ///        "DELETE_OLDEST"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "logpush": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "logpush_public_key": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "maxLength": 1024,
    ///      "minLength": 16,
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_interval": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_limit": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_technique": {
    ///      "type": "string",
    ///      "enum": [
    ///        "fixed",
    ///        "sliding"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "zdr": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigCreateGatewayBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub authentication: ::std::option::Option<bool>,
        pub cache_invalidate_on_update: bool,
        pub cache_ttl: ::std::option::Option<u64>,
        pub collect_logs: bool,
        ///gateway id
        pub id: AigConfigCreateGatewayBodyId,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_default: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub log_management: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub log_management_strategy:
            ::std::option::Option<AigConfigCreateGatewayBodyLogManagementStrategy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub logpush: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub logpush_public_key: ::std::option::Option<AigConfigCreateGatewayBodyLogpushPublicKey>,
        pub rate_limiting_interval: ::std::option::Option<u64>,
        pub rate_limiting_limit: ::std::option::Option<u64>,
        pub rate_limiting_technique: AigConfigCreateGatewayBodyRateLimitingTechnique,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub zdr: ::std::option::Option<bool>,
    }

    impl AigConfigCreateGatewayBody {
        pub fn builder() -> crate::aig::builder::AigConfigCreateGatewayBody {
            Default::default()
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigCreateGatewayBodyId(::std::string::String);

    impl ::std::ops::Deref for AigConfigCreateGatewayBodyId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigCreateGatewayBodyId> for ::std::string::String {
        fn from(value: AigConfigCreateGatewayBodyId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigCreateGatewayBodyId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigCreateGatewayBodyId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigCreateGatewayBodyId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigCreateGatewayBodyId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigCreateGatewayBodyId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigCreateGatewayBodyLogpushPublicKey`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "minLength": 16,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigCreateGatewayBodyLogpushPublicKey(::std::string::String);

    impl ::std::ops::Deref for AigConfigCreateGatewayBodyLogpushPublicKey {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigCreateGatewayBodyLogpushPublicKey> for ::std::string::String {
        fn from(value: AigConfigCreateGatewayBodyLogpushPublicKey) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigCreateGatewayBodyLogpushPublicKey {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            if value.chars().count() < 16usize {
                return Err("shorter than 16 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigCreateGatewayBodyLogpushPublicKey {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigCreateGatewayBodyLogpushPublicKey {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigCreateGatewayBodyLogpushPublicKey {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigCreateProvidersBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "alias",
    ///    "default_config",
    ///    "provider_slug",
    ///    "secret",
    ///    "secret_id"
    ///  ],
    ///  "properties": {
    ///    "alias": {
    ///      "type": "string"
    ///    },
    ///    "default_config": {
    ///      "type": "boolean"
    ///    },
    ///    "provider_slug": {
    ///      "type": "string"
    ///    },
    ///    "rate_limit": {
    ///      "type": "number"
    ///    },
    ///    "rate_limit_period": {
    ///      "type": "number"
    ///    },
    ///    "secret": {
    ///      "type": "string"
    ///    },
    ///    "secret_id": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigCreateProvidersBody {
        pub alias: ::std::string::String,
        pub default_config: bool,
        pub provider_slug: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rate_limit: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rate_limit_period: ::std::option::Option<f64>,
        pub secret: ::std::string::String,
        pub secret_id: ::std::string::String,
    }

    impl AigConfigCreateProvidersBody {
        pub fn builder() -> crate::aig::builder::AigConfigCreateProvidersBody {
            Default::default()
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigCreateProvidersGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigCreateProvidersGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigCreateProvidersGatewayId> for ::std::string::String {
        fn from(value: AigConfigCreateProvidersGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigCreateProvidersGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigCreateProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigCreateProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigCreateProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigCreateProvidersGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigDeleteDatasetGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigDeleteDatasetGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigDeleteDatasetGatewayId> for ::std::string::String {
        fn from(value: AigConfigDeleteDatasetGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigDeleteDatasetGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigDeleteDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigDeleteDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigDeleteDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigDeleteDatasetGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigDeleteEvaluationsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigDeleteEvaluationsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigDeleteEvaluationsGatewayId> for ::std::string::String {
        fn from(value: AigConfigDeleteEvaluationsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigDeleteEvaluationsGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigDeleteEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigDeleteEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigDeleteEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigDeleteEvaluationsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigDeleteGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigDeleteGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigDeleteGatewayId> for ::std::string::String {
        fn from(value: AigConfigDeleteGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigDeleteGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigDeleteGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigDeleteGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigDeleteGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigDeleteGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigDeleteGatewayLogsFiltersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "operator",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string",
    ///      "enum": [
    ///        "id",
    ///        "created_at",
    ///        "request_content_type",
    ///        "response_content_type",
    ///        "request_type",
    ///        "success",
    ///        "cached",
    ///        "provider",
    ///        "model",
    ///        "model_type",
    ///        "cost",
    ///        "tokens",
    ///        "tokens_in",
    ///        "tokens_out",
    ///        "duration",
    ///        "feedback",
    ///        "event_id",
    ///        "metadata.key",
    ///        "metadata.value",
    ///        "prompts.prompt_id",
    ///        "prompts.version_id",
    ///        "authentication",
    ///        "wholesale",
    ///        "compatibilityMode",
    ///        "dlp_action"
    ///      ]
    ///    },
    ///    "operator": {
    ///      "type": "string",
    ///      "enum": [
    ///        "eq",
    ///        "neq",
    ///        "contains",
    ///        "lt",
    ///        "gt"
    ///      ]
    ///    },
    ///    "value": {
    ///      "type": "array",
    ///      "items": {
    ///        "anyOf": [
    ///          {
    ///            "type": [
    ///              "string",
    ///              "null"
    ///            ]
    ///          },
    ///          {
    ///            "type": "number"
    ///          },
    ///          {
    ///            "type": "boolean"
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigDeleteGatewayLogsFiltersItem {
        pub key: AigConfigDeleteGatewayLogsFiltersItemKey,
        pub operator: AigConfigDeleteGatewayLogsFiltersItemOperator,
        pub value: ::std::vec::Vec<AigConfigDeleteGatewayLogsFiltersItemValueItem>,
    }

    impl AigConfigDeleteGatewayLogsFiltersItem {
        pub fn builder() -> crate::aig::builder::AigConfigDeleteGatewayLogsFiltersItem {
            Default::default()
        }
    }

    ///`AigConfigDeleteGatewayLogsFiltersItemValueItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    {
    ///      "type": "number"
    ///    },
    ///    {
    ///      "type": "boolean"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AigConfigDeleteGatewayLogsFiltersItemValueItem {
        Variant0(::std::option::Option<::std::string::String>),
        Variant1(f64),
        Variant2(bool),
    }

    impl ::std::convert::From<f64> for AigConfigDeleteGatewayLogsFiltersItemValueItem {
        fn from(value: f64) -> Self {
            Self::Variant1(value)
        }
    }

    impl ::std::convert::From<bool> for AigConfigDeleteGatewayLogsFiltersItemValueItem {
        fn from(value: bool) -> Self {
            Self::Variant2(value)
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigDeleteGatewayLogsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigDeleteGatewayLogsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigDeleteGatewayLogsGatewayId> for ::std::string::String {
        fn from(value: AigConfigDeleteGatewayLogsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigDeleteGatewayLogsGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigDeleteGatewayLogsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigDeleteGatewayLogsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigDeleteGatewayLogsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigDeleteGatewayLogsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigDeleteProvidersGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigDeleteProvidersGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigDeleteProvidersGatewayId> for ::std::string::String {
        fn from(value: AigConfigDeleteProvidersGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigDeleteProvidersGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigDeleteProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigDeleteProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigDeleteProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigDeleteProvidersGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigFetchDatasetGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigFetchDatasetGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigFetchDatasetGatewayId> for ::std::string::String {
        fn from(value: AigConfigFetchDatasetGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigFetchDatasetGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigFetchDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigFetchDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigFetchDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigFetchDatasetGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigFetchEvaluationsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigFetchEvaluationsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigFetchEvaluationsGatewayId> for ::std::string::String {
        fn from(value: AigConfigFetchEvaluationsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigFetchEvaluationsGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigFetchEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigFetchEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigFetchEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigFetchEvaluationsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigFetchGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigFetchGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigFetchGatewayId> for ::std::string::String {
        fn from(value: AigConfigFetchGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigFetchGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigFetchGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigFetchGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigFetchGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigFetchGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigGetGatewayLogDetailGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigGetGatewayLogDetailGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigGetGatewayLogDetailGatewayId> for ::std::string::String {
        fn from(value: AigConfigGetGatewayLogDetailGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigGetGatewayLogDetailGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigGetGatewayLogDetailGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigGetGatewayLogDetailGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigGetGatewayLogDetailGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigGetGatewayLogDetailGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigGetGatewayLogRequestGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigGetGatewayLogRequestGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigGetGatewayLogRequestGatewayId> for ::std::string::String {
        fn from(value: AigConfigGetGatewayLogRequestGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigGetGatewayLogRequestGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigGetGatewayLogRequestGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigGetGatewayLogRequestGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigGetGatewayLogRequestGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigGetGatewayLogRequestGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigGetGatewayLogResponseGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigGetGatewayLogResponseGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigGetGatewayLogResponseGatewayId> for ::std::string::String {
        fn from(value: AigConfigGetGatewayLogResponseGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigGetGatewayLogResponseGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigGetGatewayLogResponseGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigGetGatewayLogResponseGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigGetGatewayLogResponseGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigGetGatewayLogResponseGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigGetGatewayUrlGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigGetGatewayUrlGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigGetGatewayUrlGatewayId> for ::std::string::String {
        fn from(value: AigConfigGetGatewayUrlGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigGetGatewayUrlGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigGetGatewayUrlGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigGetGatewayUrlGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigGetGatewayUrlGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigGetGatewayUrlGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigListDatasetGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigListDatasetGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigListDatasetGatewayId> for ::std::string::String {
        fn from(value: AigConfigListDatasetGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigListDatasetGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigListDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigListDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigListDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigListDatasetGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigListEvaluationsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigListEvaluationsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigListEvaluationsGatewayId> for ::std::string::String {
        fn from(value: AigConfigListEvaluationsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigListEvaluationsGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigListEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigListEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigListEvaluationsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigListEvaluationsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigListGatewayLogsFeedback`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "deprecated": true,
    ///  "type": "number",
    ///  "enum": [
    ///    -1.0,
    ///    0.0,
    ///    1.0
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct AigConfigListGatewayLogsFeedback(f64);

    impl ::std::ops::Deref for AigConfigListGatewayLogsFeedback {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigListGatewayLogsFeedback> for f64 {
        fn from(value: AigConfigListGatewayLogsFeedback) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<f64> for AigConfigListGatewayLogsFeedback {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: f64) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if ![-1.0_f64, 0.0_f64, 1.0_f64].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigListGatewayLogsFeedback {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<f64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

    ///`AigConfigListGatewayLogsFiltersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "operator",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string",
    ///      "enum": [
    ///        "id",
    ///        "created_at",
    ///        "request_content_type",
    ///        "response_content_type",
    ///        "request_type",
    ///        "success",
    ///        "cached",
    ///        "provider",
    ///        "model",
    ///        "model_type",
    ///        "cost",
    ///        "tokens",
    ///        "tokens_in",
    ///        "tokens_out",
    ///        "duration",
    ///        "feedback",
    ///        "event_id",
    ///        "metadata.key",
    ///        "metadata.value",
    ///        "prompts.prompt_id",
    ///        "prompts.version_id",
    ///        "authentication",
    ///        "wholesale",
    ///        "compatibilityMode",
    ///        "dlp_action"
    ///      ]
    ///    },
    ///    "operator": {
    ///      "type": "string",
    ///      "enum": [
    ///        "eq",
    ///        "neq",
    ///        "contains",
    ///        "lt",
    ///        "gt"
    ///      ]
    ///    },
    ///    "value": {
    ///      "type": "array",
    ///      "items": {
    ///        "anyOf": [
    ///          {
    ///            "type": [
    ///              "string",
    ///              "null"
    ///            ]
    ///          },
    ///          {
    ///            "type": "number"
    ///          },
    ///          {
    ///            "type": "boolean"
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigListGatewayLogsFiltersItem {
        pub key: AigConfigListGatewayLogsFiltersItemKey,
        pub operator: AigConfigListGatewayLogsFiltersItemOperator,
        pub value: ::std::vec::Vec<AigConfigListGatewayLogsFiltersItemValueItem>,
    }

    impl AigConfigListGatewayLogsFiltersItem {
        pub fn builder() -> crate::aig::builder::AigConfigListGatewayLogsFiltersItem {
            Default::default()
        }
    }

    ///`AigConfigListGatewayLogsFiltersItemValueItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    {
    ///      "type": "number"
    ///    },
    ///    {
    ///      "type": "boolean"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AigConfigListGatewayLogsFiltersItemValueItem {
        Variant0(::std::option::Option<::std::string::String>),
        Variant1(f64),
        Variant2(bool),
    }

    impl ::std::convert::From<f64> for AigConfigListGatewayLogsFiltersItemValueItem {
        fn from(value: f64) -> Self {
            Self::Variant1(value)
        }
    }

    impl ::std::convert::From<bool> for AigConfigListGatewayLogsFiltersItemValueItem {
        fn from(value: bool) -> Self {
            Self::Variant2(value)
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigListGatewayLogsGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigListGatewayLogsGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigListGatewayLogsGatewayId> for ::std::string::String {
        fn from(value: AigConfigListGatewayLogsGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigListGatewayLogsGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigListGatewayLogsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigListGatewayLogsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigListGatewayLogsGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigListGatewayLogsGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigListProvidersGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigListProvidersGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigListProvidersGatewayId> for ::std::string::String {
        fn from(value: AigConfigListProvidersGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigListProvidersGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigListProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigListProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigListProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigListProvidersGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigPatchGatewayLogBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "feedback": {
    ///      "type": [
    ///        "number",
    ///        "null"
    ///      ],
    ///      "maximum": 1.0,
    ///      "minimum": -1.0
    ///    },
    ///    "metadata": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "additionalProperties": {
    ///        "anyOf": [
    ///          {
    ///            "type": "string"
    ///          },
    ///          {
    ///            "type": "number"
    ///          },
    ///          {
    ///            "type": "boolean"
    ///          }
    ///        ]
    ///      }
    ///    },
    ///    "score": {
    ///      "type": [
    ///        "number",
    ///        "null"
    ///      ],
    ///      "maximum": 100.0,
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPatchGatewayLogBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub feedback: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub metadata: ::std::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                AigConfigPatchGatewayLogBodyMetadataValue,
            >,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub score: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for AigConfigPatchGatewayLogBody {
        fn default() -> Self {
            Self {
                feedback: Default::default(),
                metadata: Default::default(),
                score: Default::default(),
            }
        }
    }

    impl AigConfigPatchGatewayLogBody {
        pub fn builder() -> crate::aig::builder::AigConfigPatchGatewayLogBody {
            Default::default()
        }
    }

    ///`AigConfigPatchGatewayLogBodyMetadataValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string"
    ///    },
    ///    {
    ///      "type": "number"
    ///    },
    ///    {
    ///      "type": "boolean"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AigConfigPatchGatewayLogBodyMetadataValue {
        String(::std::string::String),
        Number(f64),
        Boolean(bool),
    }

    impl ::std::fmt::Display for AigConfigPatchGatewayLogBodyMetadataValue {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Number(x) => x.fmt(f),
                Self::Boolean(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<f64> for AigConfigPatchGatewayLogBodyMetadataValue {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    impl ::std::convert::From<bool> for AigConfigPatchGatewayLogBodyMetadataValue {
        fn from(value: bool) -> Self {
            Self::Boolean(value)
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigPatchGatewayLogGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigPatchGatewayLogGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigPatchGatewayLogGatewayId> for ::std::string::String {
        fn from(value: AigConfigPatchGatewayLogGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigPatchGatewayLogGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigPatchGatewayLogGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigPatchGatewayLogGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigPatchGatewayLogGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigPatchGatewayLogGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elements",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "elements": {
    ///      "type": "array",
    ///      "items": {
    ///        "oneOf": [
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "next"
    ///                ],
    ///                "properties": {
    ///                  "next": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "start"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "false",
    ///                  "true"
    ///                ],
    ///                "properties": {
    ///                  "false": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "true": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "properties": {
    ///                  "conditions": {
    ///                    "type": "object"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "conditional"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "additionalProperties": {
    ///                  "type": "object",
    ///                  "required": [
    ///                    "elementId"
    ///                  ],
    ///                  "properties": {
    ///                    "elementId": {
    ///                      "type": "string"
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "percentage"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "fallback",
    ///                  "success"
    ///                ],
    ///                "properties": {
    ///                  "fallback": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "success": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "required": [
    ///                  "key",
    ///                  "limit",
    ///                  "limitType",
    ///                  "window"
    ///                ],
    ///                "properties": {
    ///                  "key": {
    ///                    "type": "string"
    ///                  },
    ///                  "limit": {
    ///                    "type": "number"
    ///                  },
    ///                  "limitType": {
    ///                    "type": "string",
    ///                    "enum": [
    ///                      "count",
    ///                      "cost"
    ///                    ]
    ///                  },
    ///                  "window": {
    ///                    "type": "number"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "rate"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "fallback",
    ///                  "success"
    ///                ],
    ///                "properties": {
    ///                  "fallback": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "success": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "required": [
    ///                  "model",
    ///                  "provider",
    ///                  "retries",
    ///                  "timeout"
    ///                ],
    ///                "properties": {
    ///                  "model": {
    ///                    "type": "string"
    ///                  },
    ///                  "provider": {
    ///                    "type": "string"
    ///                  },
    ///                  "retries": {
    ///                    "type": "number"
    ///                  },
    ///                  "timeout": {
    ///                    "type": "number"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "model"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "additionalProperties": {
    ///                  "type": "object",
    ///                  "required": [
    ///                    "elementId"
    ///                  ],
    ///                  "properties": {
    ///                    "elementId": {
    ///                      "type": "string"
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "end"
    ///                ]
    ///              }
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBody {
        pub elements: ::std::vec::Vec<AigConfigPostGatewayDynamicRouteBodyElementsItem>,
        pub name: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBody {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteBody {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "next"
    ///          ],
    ///          "properties": {
    ///            "next": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "start"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "false",
    ///            "true"
    ///          ],
    ///          "properties": {
    ///            "false": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "true": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "properties": {
    ///            "conditions": {
    ///              "type": "object"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "conditional"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "additionalProperties": {
    ///            "type": "object",
    ///            "required": [
    ///              "elementId"
    ///            ],
    ///            "properties": {
    ///              "elementId": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "percentage"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "fallback",
    ///            "success"
    ///          ],
    ///          "properties": {
    ///            "fallback": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "success": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "required": [
    ///            "key",
    ///            "limit",
    ///            "limitType",
    ///            "window"
    ///          ],
    ///          "properties": {
    ///            "key": {
    ///              "type": "string"
    ///            },
    ///            "limit": {
    ///              "type": "number"
    ///            },
    ///            "limitType": {
    ///              "type": "string",
    ///              "enum": [
    ///                "count",
    ///                "cost"
    ///              ]
    ///            },
    ///            "window": {
    ///              "type": "number"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "rate"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "fallback",
    ///            "success"
    ///          ],
    ///          "properties": {
    ///            "fallback": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "success": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "required": [
    ///            "model",
    ///            "provider",
    ///            "retries",
    ///            "timeout"
    ///          ],
    ///          "properties": {
    ///            "model": {
    ///              "type": "string"
    ///            },
    ///            "provider": {
    ///              "type": "string"
    ///            },
    ///            "retries": {
    ///              "type": "number"
    ///            },
    ///            "timeout": {
    ///              "type": "number"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "model"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "additionalProperties": {
    ///            "type": "object",
    ///            "required": [
    ///              "elementId"
    ///            ],
    ///            "properties": {
    ///              "elementId": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "end"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(tag = "type")]
    pub enum AigConfigPostGatewayDynamicRouteBodyElementsItem {
        #[serde(rename = "start")]
        Start {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs,
        },
        #[serde(rename = "conditional")]
        Conditional {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteBodyElementsItemProperties,
        },
        #[serde(rename = "percentage")]
        Percentage {
            id: ::std::string::String,
            outputs: ::std::collections::HashMap<
                ::std::string::String,
                AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue,
            >,
        },
        #[serde(rename = "rate")]
        Rate {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteBodyElementsItemProperties,
        },
        #[serde(rename = "model")]
        Model {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteBodyElementsItemProperties,
        },
        #[serde(rename = "end")]
        End {
            id: ::std::string::String,
            outputs: ::std::collections::HashMap<
                ::std::string::String,
                AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue,
            >,
        },
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "next"
    ///  ],
    ///  "properties": {
    ///    "next": {
    ///      "type": "object",
    ///      "required": [
    ///        "elementId"
    ///      ],
    ///      "properties": {
    ///        "elementId": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs {
        pub next: AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsNext,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputs {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFallback`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFallback {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFallback {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFallback
        {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFalse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFalse {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFalse {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsFalse {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsNext`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsNext {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsNext {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsNext {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsSuccess`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsSuccess {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsSuccess {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsSuccess
        {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsTrue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsTrue {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsTrue {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsTrue {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemOutputsValue {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteBodyElementsItemProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "conditions": {
    ///      "type": "object"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteBodyElementsItemProperties {
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub conditions: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    }

    impl ::std::default::Default for AigConfigPostGatewayDynamicRouteBodyElementsItemProperties {
        fn default() -> Self {
            Self {
                conditions: Default::default(),
            }
        }
    }

    impl AigConfigPostGatewayDynamicRouteBodyElementsItemProperties {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteBodyElementsItemProperties {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteDeploymentBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "comment",
    ///    "version_id"
    ///  ],
    ///  "properties": {
    ///    "comment": {
    ///      "examples": [
    ///        "Route Deployment Comment"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "version_id": {
    ///      "examples": [
    ///        "54442216"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteDeploymentBody {
        pub comment: ::std::string::String,
        pub version_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteDeploymentBody {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteDeploymentBody {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "comment",
    ///    "elements"
    ///  ],
    ///  "properties": {
    ///    "comment": {
    ///      "examples": [
    ///        "Route Version Comment"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "elements": {
    ///      "type": "array",
    ///      "items": {
    ///        "oneOf": [
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "next"
    ///                ],
    ///                "properties": {
    ///                  "next": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "start"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "false",
    ///                  "true"
    ///                ],
    ///                "properties": {
    ///                  "false": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "true": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "properties": {
    ///                  "conditions": {
    ///                    "type": "object"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "conditional"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "additionalProperties": {
    ///                  "type": "object",
    ///                  "required": [
    ///                    "elementId"
    ///                  ],
    ///                  "properties": {
    ///                    "elementId": {
    ///                      "type": "string"
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "percentage"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "fallback",
    ///                  "success"
    ///                ],
    ///                "properties": {
    ///                  "fallback": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "success": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "required": [
    ///                  "key",
    ///                  "limit",
    ///                  "limitType",
    ///                  "window"
    ///                ],
    ///                "properties": {
    ///                  "key": {
    ///                    "type": "string"
    ///                  },
    ///                  "limit": {
    ///                    "type": "number"
    ///                  },
    ///                  "limitType": {
    ///                    "type": "string",
    ///                    "enum": [
    ///                      "count",
    ///                      "cost"
    ///                    ]
    ///                  },
    ///                  "window": {
    ///                    "type": "number"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "rate"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "properties",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "required": [
    ///                  "fallback",
    ///                  "success"
    ///                ],
    ///                "properties": {
    ///                  "fallback": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  },
    ///                  "success": {
    ///                    "type": "object",
    ///                    "required": [
    ///                      "elementId"
    ///                    ],
    ///                    "properties": {
    ///                      "elementId": {
    ///                        "type": "string"
    ///                      }
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "properties": {
    ///                "type": "object",
    ///                "required": [
    ///                  "model",
    ///                  "provider",
    ///                  "retries",
    ///                  "timeout"
    ///                ],
    ///                "properties": {
    ///                  "model": {
    ///                    "type": "string"
    ///                  },
    ///                  "provider": {
    ///                    "type": "string"
    ///                  },
    ///                  "retries": {
    ///                    "type": "number"
    ///                  },
    ///                  "timeout": {
    ///                    "type": "number"
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "model"
    ///                ]
    ///              }
    ///            }
    ///          },
    ///          {
    ///            "type": "object",
    ///            "required": [
    ///              "id",
    ///              "outputs",
    ///              "type"
    ///            ],
    ///            "properties": {
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "outputs": {
    ///                "type": "object",
    ///                "additionalProperties": {
    ///                  "type": "object",
    ///                  "required": [
    ///                    "elementId"
    ///                  ],
    ///                  "properties": {
    ///                    "elementId": {
    ///                      "type": "string"
    ///                    }
    ///                  }
    ///                }
    ///              },
    ///              "type": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "end"
    ///                ]
    ///              }
    ///            }
    ///          }
    ///        ]
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBody {
        pub comment: ::std::string::String,
        pub elements: ::std::vec::Vec<AigConfigPostGatewayDynamicRouteVersionBodyElementsItem>,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBody {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteVersionBody {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "next"
    ///          ],
    ///          "properties": {
    ///            "next": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "start"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "false",
    ///            "true"
    ///          ],
    ///          "properties": {
    ///            "false": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "true": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "properties": {
    ///            "conditions": {
    ///              "type": "object"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "conditional"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "additionalProperties": {
    ///            "type": "object",
    ///            "required": [
    ///              "elementId"
    ///            ],
    ///            "properties": {
    ///              "elementId": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "percentage"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "fallback",
    ///            "success"
    ///          ],
    ///          "properties": {
    ///            "fallback": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "success": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "required": [
    ///            "key",
    ///            "limit",
    ///            "limitType",
    ///            "window"
    ///          ],
    ///          "properties": {
    ///            "key": {
    ///              "type": "string"
    ///            },
    ///            "limit": {
    ///              "type": "number"
    ///            },
    ///            "limitType": {
    ///              "type": "string",
    ///              "enum": [
    ///                "count",
    ///                "cost"
    ///              ]
    ///            },
    ///            "window": {
    ///              "type": "number"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "rate"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "properties",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "required": [
    ///            "fallback",
    ///            "success"
    ///          ],
    ///          "properties": {
    ///            "fallback": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            },
    ///            "success": {
    ///              "type": "object",
    ///              "required": [
    ///                "elementId"
    ///              ],
    ///              "properties": {
    ///                "elementId": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "properties": {
    ///          "type": "object",
    ///          "required": [
    ///            "model",
    ///            "provider",
    ///            "retries",
    ///            "timeout"
    ///          ],
    ///          "properties": {
    ///            "model": {
    ///              "type": "string"
    ///            },
    ///            "provider": {
    ///              "type": "string"
    ///            },
    ///            "retries": {
    ///              "type": "number"
    ///            },
    ///            "timeout": {
    ///              "type": "number"
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "model"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "outputs",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "type": "string"
    ///        },
    ///        "outputs": {
    ///          "type": "object",
    ///          "additionalProperties": {
    ///            "type": "object",
    ///            "required": [
    ///              "elementId"
    ///            ],
    ///            "properties": {
    ///              "elementId": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "end"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(tag = "type")]
    pub enum AigConfigPostGatewayDynamicRouteVersionBodyElementsItem {
        #[serde(rename = "start")]
        Start {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs,
        },
        #[serde(rename = "conditional")]
        Conditional {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties,
        },
        #[serde(rename = "percentage")]
        Percentage {
            id: ::std::string::String,
            outputs: ::std::collections::HashMap<
                ::std::string::String,
                AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue,
            >,
        },
        #[serde(rename = "rate")]
        Rate {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties,
        },
        #[serde(rename = "model")]
        Model {
            id: ::std::string::String,
            outputs: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs,
            properties: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties,
        },
        #[serde(rename = "end")]
        End {
            id: ::std::string::String,
            outputs: ::std::collections::HashMap<
                ::std::string::String,
                AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue,
            >,
        },
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "next"
    ///  ],
    ///  "properties": {
    ///    "next": {
    ///      "type": "object",
    ///      "required": [
    ///        "elementId"
    ///      ],
    ///      "properties": {
    ///        "elementId": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs {
        pub next: AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsNext,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs {
        pub fn builder() -> crate::aig::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputs
        {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFallback`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFallback {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFallback {
        pub fn builder(
        ) -> crate::aig::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFallback
        {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFalse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFalse {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFalse {
        pub fn builder(
        ) -> crate::aig::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsFalse {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsNext`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsNext {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsNext {
        pub fn builder(
        ) -> crate::aig::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsNext {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsSuccess`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsSuccess {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsSuccess {
        pub fn builder(
        ) -> crate::aig::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsSuccess
        {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsTrue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsTrue {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsTrue {
        pub fn builder(
        ) -> crate::aig::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsTrue {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "elementId"
    ///  ],
    ///  "properties": {
    ///    "elementId": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue {
        #[serde(rename = "elementId")]
        pub element_id: ::std::string::String,
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue {
        pub fn builder(
        ) -> crate::aig::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemOutputsValue {
            Default::default()
        }
    }

    ///`AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "conditions": {
    ///      "type": "object"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties {
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub conditions: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    }

    impl ::std::default::Default for AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties {
        fn default() -> Self {
            Self {
                conditions: Default::default(),
            }
        }
    }

    impl AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties {
        pub fn builder(
        ) -> crate::aig::builder::AigConfigPostGatewayDynamicRouteVersionBodyElementsItemProperties {
            Default::default()
        }
    }

    ///`AigConfigUpdateDatasetBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enable",
    ///    "filters",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "enable": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "filters": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "key",
    ///          "operator",
    ///          "value"
    ///        ],
    ///        "properties": {
    ///          "key": {
    ///            "type": "string",
    ///            "enum": [
    ///              "created_at",
    ///              "request_content_type",
    ///              "response_content_type",
    ///              "success",
    ///              "cached",
    ///              "provider",
    ///              "model",
    ///              "cost",
    ///              "tokens",
    ///              "tokens_in",
    ///              "tokens_out",
    ///              "duration",
    ///              "feedback"
    ///            ],
    ///            "x-auditable": true
    ///          },
    ///          "operator": {
    ///            "type": "string",
    ///            "enum": [
    ///              "eq",
    ///              "contains",
    ///              "lt",
    ///              "gt"
    ///            ],
    ///            "x-auditable": true
    ///          },
    ///          "value": {
    ///            "type": "array",
    ///            "items": {
    ///              "anyOf": [
    ///                {
    ///                  "type": "string"
    ///                },
    ///                {
    ///                  "type": "number"
    ///                },
    ///                {
    ///                  "type": "boolean"
    ///                }
    ///              ]
    ///            },
    ///            "x-auditable": true
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "name": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateDatasetBody {
        pub enable: bool,
        pub filters: ::std::vec::Vec<AigConfigUpdateDatasetBodyFiltersItem>,
        pub name: ::std::string::String,
    }

    impl AigConfigUpdateDatasetBody {
        pub fn builder() -> crate::aig::builder::AigConfigUpdateDatasetBody {
            Default::default()
        }
    }

    ///`AigConfigUpdateDatasetBodyFiltersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "operator",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string",
    ///      "enum": [
    ///        "created_at",
    ///        "request_content_type",
    ///        "response_content_type",
    ///        "success",
    ///        "cached",
    ///        "provider",
    ///        "model",
    ///        "cost",
    ///        "tokens",
    ///        "tokens_in",
    ///        "tokens_out",
    ///        "duration",
    ///        "feedback"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "operator": {
    ///      "type": "string",
    ///      "enum": [
    ///        "eq",
    ///        "contains",
    ///        "lt",
    ///        "gt"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "value": {
    ///      "type": "array",
    ///      "items": {
    ///        "anyOf": [
    ///          {
    ///            "type": "string"
    ///          },
    ///          {
    ///            "type": "number"
    ///          },
    ///          {
    ///            "type": "boolean"
    ///          }
    ///        ]
    ///      },
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateDatasetBodyFiltersItem {
        pub key: AigConfigUpdateDatasetBodyFiltersItemKey,
        pub operator: AigConfigUpdateDatasetBodyFiltersItemOperator,
        pub value: ::std::vec::Vec<AigConfigUpdateDatasetBodyFiltersItemValueItem>,
    }

    impl AigConfigUpdateDatasetBodyFiltersItem {
        pub fn builder() -> crate::aig::builder::AigConfigUpdateDatasetBodyFiltersItem {
            Default::default()
        }
    }

    ///`AigConfigUpdateDatasetBodyFiltersItemValueItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "string"
    ///    },
    ///    {
    ///      "type": "number"
    ///    },
    ///    {
    ///      "type": "boolean"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum AigConfigUpdateDatasetBodyFiltersItemValueItem {
        String(::std::string::String),
        Number(f64),
        Boolean(bool),
    }

    impl ::std::fmt::Display for AigConfigUpdateDatasetBodyFiltersItemValueItem {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::String(x) => x.fmt(f),
                Self::Number(x) => x.fmt(f),
                Self::Boolean(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<f64> for AigConfigUpdateDatasetBodyFiltersItemValueItem {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    impl ::std::convert::From<bool> for AigConfigUpdateDatasetBodyFiltersItemValueItem {
        fn from(value: bool) -> Self {
            Self::Boolean(value)
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigUpdateDatasetGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigUpdateDatasetGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigUpdateDatasetGatewayId> for ::std::string::String {
        fn from(value: AigConfigUpdateDatasetGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigUpdateDatasetGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigUpdateDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigUpdateDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigUpdateDatasetGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigUpdateDatasetGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigUpdateGatewayBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "cache_invalidate_on_update",
    ///    "cache_ttl",
    ///    "collect_logs",
    ///    "rate_limiting_interval",
    ///    "rate_limiting_limit",
    ///    "rate_limiting_technique"
    ///  ],
    ///  "properties": {
    ///    "authentication": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "cache_invalidate_on_update": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "cache_ttl": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "collect_logs": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "dlp": {
    ///      "anyOf": [
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "action",
    ///            "enabled",
    ///            "profiles"
    ///          ],
    ///          "properties": {
    ///            "action": {
    ///              "type": "string",
    ///              "enum": [
    ///                "BLOCK",
    ///                "FLAG"
    ///              ]
    ///            },
    ///            "enabled": {
    ///              "type": "boolean"
    ///            },
    ///            "profiles": {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "enabled",
    ///            "policies"
    ///          ],
    ///          "properties": {
    ///            "enabled": {
    ///              "type": "boolean"
    ///            },
    ///            "policies": {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "object",
    ///                "required": [
    ///                  "action",
    ///                  "check",
    ///                  "enabled",
    ///                  "id",
    ///                  "profiles"
    ///                ],
    ///                "properties": {
    ///                  "action": {
    ///                    "type": "string",
    ///                    "enum": [
    ///                      "FLAG",
    ///                      "BLOCK"
    ///                    ]
    ///                  },
    ///                  "check": {
    ///                    "type": "array",
    ///                    "items": {
    ///                      "type": "string",
    ///                      "enum": [
    ///                        "REQUEST",
    ///                        "RESPONSE"
    ///                      ]
    ///                    }
    ///                  },
    ///                  "enabled": {
    ///                    "type": "boolean"
    ///                  },
    ///                  "id": {
    ///                    "type": "string"
    ///                  },
    ///                  "profiles": {
    ///                    "type": "array",
    ///                    "items": {
    ///                      "type": "string"
    ///                    }
    ///                  }
    ///                }
    ///              }
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    "is_default": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "log_management": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "maximum": 10000000.0,
    ///      "minimum": 10000.0,
    ///      "x-auditable": true
    ///    },
    ///    "log_management_strategy": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        "STOP_INSERTING",
    ///        "DELETE_OLDEST"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "logpush": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "logpush_public_key": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "maxLength": 1024,
    ///      "minLength": 16,
    ///      "x-auditable": true
    ///    },
    ///    "otel": {
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "authorization",
    ///          "headers",
    ///          "url"
    ///        ],
    ///        "properties": {
    ///          "authorization": {
    ///            "type": "string"
    ///          },
    ///          "headers": {
    ///            "type": "object",
    ///            "additionalProperties": {
    ///              "type": "string"
    ///            }
    ///          },
    ///          "url": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_interval": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_limit": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "minimum": 0.0,
    ///      "x-auditable": true
    ///    },
    ///    "rate_limiting_technique": {
    ///      "type": "string",
    ///      "enum": [
    ///        "fixed",
    ///        "sliding"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "store_id": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "stripe": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "required": [
    ///        "authorization",
    ///        "usage_events"
    ///      ],
    ///      "properties": {
    ///        "authorization": {
    ///          "type": "string"
    ///        },
    ///        "usage_events": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "required": [
    ///              "payload"
    ///            ],
    ///            "properties": {
    ///              "payload": {
    ///                "type": "string"
    ///              }
    ///            }
    ///          }
    ///        }
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "zdr": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub authentication: ::std::option::Option<bool>,
        pub cache_invalidate_on_update: bool,
        pub cache_ttl: ::std::option::Option<u64>,
        pub collect_logs: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dlp: ::std::option::Option<AigConfigUpdateGatewayBodyDlp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_default: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub log_management: ::std::option::Option<i64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub log_management_strategy:
            ::std::option::Option<AigConfigUpdateGatewayBodyLogManagementStrategy>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub logpush: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub logpush_public_key: ::std::option::Option<AigConfigUpdateGatewayBodyLogpushPublicKey>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub otel: ::std::option::Option<::std::vec::Vec<AigConfigUpdateGatewayBodyOtelItem>>,
        pub rate_limiting_interval: ::std::option::Option<u64>,
        pub rate_limiting_limit: ::std::option::Option<u64>,
        pub rate_limiting_technique: AigConfigUpdateGatewayBodyRateLimitingTechnique,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub store_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub stripe: ::std::option::Option<AigConfigUpdateGatewayBodyStripe>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub zdr: ::std::option::Option<bool>,
    }

    impl AigConfigUpdateGatewayBody {
        pub fn builder() -> crate::aig::builder::AigConfigUpdateGatewayBody {
            Default::default()
        }
    }

    ///`AigConfigUpdateGatewayBodyDlp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "action",
    ///        "enabled",
    ///        "profiles"
    ///      ],
    ///      "properties": {
    ///        "action": {
    ///          "type": "string",
    ///          "enum": [
    ///            "BLOCK",
    ///            "FLAG"
    ///          ]
    ///        },
    ///        "enabled": {
    ///          "type": "boolean"
    ///        },
    ///        "profiles": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "enabled",
    ///        "policies"
    ///      ],
    ///      "properties": {
    ///        "enabled": {
    ///          "type": "boolean"
    ///        },
    ///        "policies": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "required": [
    ///              "action",
    ///              "check",
    ///              "enabled",
    ///              "id",
    ///              "profiles"
    ///            ],
    ///            "properties": {
    ///              "action": {
    ///                "type": "string",
    ///                "enum": [
    ///                  "FLAG",
    ///                  "BLOCK"
    ///                ]
    ///              },
    ///              "check": {
    ///                "type": "array",
    ///                "items": {
    ///                  "type": "string",
    ///                  "enum": [
    ///                    "REQUEST",
    ///                    "RESPONSE"
    ///                  ]
    ///                }
    ///              },
    ///              "enabled": {
    ///                "type": "boolean"
    ///              },
    ///              "id": {
    ///                "type": "string"
    ///              },
    ///              "profiles": {
    ///                "type": "array",
    ///                "items": {
    ///                  "type": "string"
    ///                }
    ///              }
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
    #[serde(untagged)]
    pub enum AigConfigUpdateGatewayBodyDlp {
        Variant0 {
            action: AigConfigUpdateGatewayBodyDlpVariant0Action,
            enabled: bool,
            profiles: ::std::vec::Vec<::std::string::String>,
        },
        Variant1 {
            enabled: bool,
            policies: ::std::vec::Vec<AigConfigUpdateGatewayBodyDlpVariant1PoliciesItem>,
        },
    }

    ///`AigConfigUpdateGatewayBodyDlpVariant1PoliciesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "action",
    ///    "check",
    ///    "enabled",
    ///    "id",
    ///    "profiles"
    ///  ],
    ///  "properties": {
    ///    "action": {
    ///      "type": "string",
    ///      "enum": [
    ///        "FLAG",
    ///        "BLOCK"
    ///      ]
    ///    },
    ///    "check": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "enum": [
    ///          "REQUEST",
    ///          "RESPONSE"
    ///        ]
    ///      }
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string"
    ///    },
    ///    "profiles": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayBodyDlpVariant1PoliciesItem {
        pub action: AigConfigUpdateGatewayBodyDlpVariant1PoliciesItemAction,
        pub check: ::std::vec::Vec<AigConfigUpdateGatewayBodyDlpVariant1PoliciesItemCheckItem>,
        pub enabled: bool,
        pub id: ::std::string::String,
        pub profiles: ::std::vec::Vec<::std::string::String>,
    }

    impl AigConfigUpdateGatewayBodyDlpVariant1PoliciesItem {
        pub fn builder() -> crate::aig::builder::AigConfigUpdateGatewayBodyDlpVariant1PoliciesItem {
            Default::default()
        }
    }

    ///`AigConfigUpdateGatewayBodyLogpushPublicKey`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "minLength": 16,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigUpdateGatewayBodyLogpushPublicKey(::std::string::String);

    impl ::std::ops::Deref for AigConfigUpdateGatewayBodyLogpushPublicKey {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigUpdateGatewayBodyLogpushPublicKey> for ::std::string::String {
        fn from(value: AigConfigUpdateGatewayBodyLogpushPublicKey) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigUpdateGatewayBodyLogpushPublicKey {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            if value.chars().count() < 16usize {
                return Err("shorter than 16 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigUpdateGatewayBodyLogpushPublicKey {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigUpdateGatewayBodyLogpushPublicKey {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigUpdateGatewayBodyLogpushPublicKey {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigUpdateGatewayBodyOtelItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "authorization",
    ///    "headers",
    ///    "url"
    ///  ],
    ///  "properties": {
    ///    "authorization": {
    ///      "type": "string"
    ///    },
    ///    "headers": {
    ///      "type": "object",
    ///      "additionalProperties": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "url": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayBodyOtelItem {
        pub authorization: ::std::string::String,
        pub headers: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        pub url: ::std::string::String,
    }

    impl AigConfigUpdateGatewayBodyOtelItem {
        pub fn builder() -> crate::aig::builder::AigConfigUpdateGatewayBodyOtelItem {
            Default::default()
        }
    }

    ///`AigConfigUpdateGatewayBodyStripe`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "authorization",
    ///    "usage_events"
    ///  ],
    ///  "properties": {
    ///    "authorization": {
    ///      "type": "string"
    ///    },
    ///    "usage_events": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "payload"
    ///        ],
    ///        "properties": {
    ///          "payload": {
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayBodyStripe {
        pub authorization: ::std::string::String,
        pub usage_events: ::std::vec::Vec<AigConfigUpdateGatewayBodyStripeUsageEventsItem>,
    }

    impl AigConfigUpdateGatewayBodyStripe {
        pub fn builder() -> crate::aig::builder::AigConfigUpdateGatewayBodyStripe {
            Default::default()
        }
    }

    ///`AigConfigUpdateGatewayBodyStripeUsageEventsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "payload"
    ///  ],
    ///  "properties": {
    ///    "payload": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayBodyStripeUsageEventsItem {
        pub payload: ::std::string::String,
    }

    impl AigConfigUpdateGatewayBodyStripeUsageEventsItem {
        pub fn builder() -> crate::aig::builder::AigConfigUpdateGatewayBodyStripeUsageEventsItem {
            Default::default()
        }
    }

    ///`AigConfigUpdateGatewayDynamicRouteBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "name": {
    ///      "examples": [
    ///        "Route Name"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateGatewayDynamicRouteBody {
        pub name: ::std::string::String,
    }

    impl AigConfigUpdateGatewayDynamicRouteBody {
        pub fn builder() -> crate::aig::builder::AigConfigUpdateGatewayDynamicRouteBody {
            Default::default()
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigUpdateGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigUpdateGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigUpdateGatewayId> for ::std::string::String {
        fn from(value: AigConfigUpdateGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigUpdateGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigUpdateGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigUpdateGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigUpdateGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigUpdateGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`AigConfigUpdateProvidersBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "secret"
    ///  ],
    ///  "properties": {
    ///    "secret": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct AigConfigUpdateProvidersBody {
        pub secret: ::std::string::String,
    }

    impl AigConfigUpdateProvidersBody {
        pub fn builder() -> crate::aig::builder::AigConfigUpdateProvidersBody {
            Default::default()
        }
    }

    ///gateway id
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "gateway id",
    ///  "examples": [
    ///    "my-gateway"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 1,
    ///  "pattern": "^[a-z0-9_]+(?:-[a-z0-9_]+)*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct AigConfigUpdateProvidersGatewayId(::std::string::String);

    impl ::std::ops::Deref for AigConfigUpdateProvidersGatewayId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<AigConfigUpdateProvidersGatewayId> for ::std::string::String {
        fn from(value: AigConfigUpdateProvidersGatewayId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for AigConfigUpdateProvidersGatewayId {
        type Err = crate::aig::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 1usize {
                return Err("shorter than 1 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-z0-9_]+(?:-[a-z0-9_]+)*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z0-9_]+(?:-[a-z0-9_]+)*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for AigConfigUpdateProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for AigConfigUpdateProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for AigConfigUpdateProvidersGatewayId {
        type Error = crate::aig::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::aig::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for AigConfigUpdateProvidersGatewayId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::aig::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
