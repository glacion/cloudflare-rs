use crate::health::types::*;

    ///`HealthchecksApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/healthchecks_api-response-common"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {}
    ///        },
    ///        "result_info": {
    ///          "$ref": "#/components/schemas/healthchecks_result_info"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksApiResponseCollection {
        pub errors: HealthchecksMessages,
        pub messages: HealthchecksMessages,
        pub result: ::std::vec::Vec<::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<HealthchecksResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl HealthchecksApiResponseCollection {
        pub fn builder() -> crate::health::builder::HealthchecksApiResponseCollection {
            Default::default()
        }
    }

    ///`HealthchecksApiResponseCommon`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "errors",
    ///    "messages",
    ///    "result",
    ///    "success"
    ///  ],
    ///  "properties": {
    ///    "errors": {
    ///      "$ref": "#/components/schemas/healthchecks_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/healthchecks_messages"
    ///    },
    ///    "result": {
    ///      "anyOf": [
    ///        {
    ///          "type": "object"
    ///        },
    ///        {
    ///          "type": "array",
    ///          "items": {}
    ///        },
    ///        {
    ///          "type": "string"
    ///        }
    ///      ]
    ///    },
    ///    "success": {
    ///      "description": "Whether the API call was successful.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "enum": [
    ///        true
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksApiResponseCommon {
        pub errors: HealthchecksMessages,
        pub messages: HealthchecksMessages,
        pub result: HealthchecksApiResponseCommonResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl HealthchecksApiResponseCommon {
        pub fn builder() -> crate::health::builder::HealthchecksApiResponseCommon {
            Default::default()
        }
    }

    ///`HealthchecksApiResponseCommonFailure`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "errors",
    ///    "messages",
    ///    "result",
    ///    "success"
    ///  ],
    ///  "properties": {
    ///    "errors": {
    ///      "examples": [
    ///        [
    ///          {
    ///            "code": 7003,
    ///            "message": "No route for the URI"
    ///          }
    ///        ]
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/healthchecks_messages"
    ///        }
    ///      ],
    ///      "minLength": 1
    ///    },
    ///    "messages": {
    ///      "examples": [
    ///        []
    ///      ],
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/healthchecks_messages"
    ///        }
    ///      ]
    ///    },
    ///    "result": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        null
    ///      ]
    ///    },
    ///    "success": {
    ///      "description": "Whether the API call was successful.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean",
    ///      "enum": [
    ///        false
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<HealthchecksApiResponseCommonFailureErrorsItem>,
        pub messages: HealthchecksMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl HealthchecksApiResponseCommonFailure {
        pub fn builder() -> crate::health::builder::HealthchecksApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`HealthchecksApiResponseCommonFailureErrorsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "uniqueItems": true,
    ///  "required": [
    ///    "code",
    ///    "message"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "type": "integer",
    ///      "minimum": 1000.0
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksApiResponseCommonFailureErrorsItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl HealthchecksApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::health::builder::HealthchecksApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`HealthchecksApiResponseCommonResult`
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
    pub enum HealthchecksApiResponseCommonResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Value>),
        String(::std::string::String),
    }

    ///`HealthchecksApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/healthchecks_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "oneOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "type": "string"
    ///            }
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksApiResponseSingle {
        pub errors: HealthchecksMessages,
        pub messages: HealthchecksMessages,
        pub result: HealthchecksApiResponseSingleResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl HealthchecksApiResponseSingle {
        pub fn builder() -> crate::health::builder::HealthchecksApiResponseSingle {
            Default::default()
        }
    }

    ///`HealthchecksApiResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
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
    pub enum HealthchecksApiResponseSingleResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        String(::std::string::String),
    }

    ///A list of regions from which to run health checks. Null means Cloudflare
    /// will pick a default region.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A list of regions from which to run health checks. Null
    /// means Cloudflare will pick a default region.",
    ///  "examples": [
    ///    [
    ///      "WEU",
    ///      "ENAM"
    ///    ]
    ///  ],
    ///  "type": [
    ///    "array",
    ///    "null"
    ///  ],
    ///  "items": {
    ///    "description": "WNAM: Western North America, ENAM: Eastern North
    /// America, WEU: Western Europe, EEU: Eastern Europe, NSAM: Northern South
    /// America, SSAM: Southern South America, OC: Oceania, ME: Middle East,
    /// NAF: North Africa, SAF: South Africa, IN: India, SEAS: South East Asia,
    /// NEAS: North East Asia, ALL_REGIONS: all regions (BUSINESS and ENTERPRISE
    /// customers only).",
    ///    "type": "string",
    ///    "enum": [
    ///      "WNAM",
    ///      "ENAM",
    ///      "WEU",
    ///      "EEU",
    ///      "NSAM",
    ///      "SSAM",
    ///      "OC",
    ///      "ME",
    ///      "NAF",
    ///      "SAF",
    ///      "SEAS",
    ///      "NEAS",
    ///      "ALL_REGIONS"
    ///    ]
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HealthchecksCheckRegions(
        pub ::std::option::Option<::std::vec::Vec<HealthchecksCheckRegionsInnerItem>>,
    );

    impl ::std::ops::Deref for HealthchecksCheckRegions {
        type Target = ::std::option::Option<::std::vec::Vec<HealthchecksCheckRegionsInnerItem>>;
        fn deref(
            &self,
        ) -> &::std::option::Option<::std::vec::Vec<HealthchecksCheckRegionsInnerItem>> {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksCheckRegions>
        for ::std::option::Option<::std::vec::Vec<HealthchecksCheckRegionsInnerItem>>
    {
        fn from(value: HealthchecksCheckRegions) -> Self {
            value.0
        }
    }

    ///The number of consecutive fails required from a health check before
    /// changing the health to unhealthy.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of consecutive fails required from a health
    /// check before changing the health to unhealthy.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HealthchecksConsecutiveFails(pub i64);

    impl ::std::ops::Deref for HealthchecksConsecutiveFails {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksConsecutiveFails> for i64 {
        fn from(value: HealthchecksConsecutiveFails) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for HealthchecksConsecutiveFails {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for HealthchecksConsecutiveFails {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for HealthchecksConsecutiveFails {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for HealthchecksConsecutiveFails {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for HealthchecksConsecutiveFails {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The number of consecutive successes required from a health check before
    /// changing the health to healthy.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of consecutive successes required from a
    /// health check before changing the health to healthy.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HealthchecksConsecutiveSuccesses(pub i64);

    impl ::std::ops::Deref for HealthchecksConsecutiveSuccesses {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksConsecutiveSuccesses> for i64 {
        fn from(value: HealthchecksConsecutiveSuccesses) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for HealthchecksConsecutiveSuccesses {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for HealthchecksConsecutiveSuccesses {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for HealthchecksConsecutiveSuccesses {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for HealthchecksConsecutiveSuccesses {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for HealthchecksConsecutiveSuccesses {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`HealthchecksHealthchecks`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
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
    ///    "created_on": {
    ///      "$ref": "#/components/schemas/healthchecks_timestamp"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/healthchecks_description"
    ///    },
    ///    "failure_reason": {
    ///      "$ref": "#/components/schemas/healthchecks_failure_reason"
    ///    },
    ///    "http_config": {
    ///      "$ref": "#/components/schemas/healthchecks_http_config"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/healthchecks_identifier"
    ///    },
    ///    "interval": {
    ///      "$ref": "#/components/schemas/healthchecks_interval"
    ///    },
    ///    "modified_on": {
    ///      "$ref": "#/components/schemas/healthchecks_timestamp"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/healthchecks_name"
    ///    },
    ///    "retries": {
    ///      "$ref": "#/components/schemas/healthchecks_retries"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/healthchecks_status"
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
    pub struct HealthchecksHealthchecks {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address: ::std::option::Option<HealthchecksAddress>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub check_regions: ::std::option::Option<HealthchecksCheckRegions>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consecutive_fails: ::std::option::Option<HealthchecksConsecutiveFails>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consecutive_successes: ::std::option::Option<HealthchecksConsecutiveSuccesses>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<HealthchecksTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<HealthchecksDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub failure_reason: ::std::option::Option<HealthchecksFailureReason>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub http_config: ::std::option::Option<HealthchecksHttpConfig>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<HealthchecksIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub interval: ::std::option::Option<HealthchecksInterval>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<HealthchecksTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<HealthchecksName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub retries: ::std::option::Option<HealthchecksRetries>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<HealthchecksStatus>,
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

    impl ::std::default::Default for HealthchecksHealthchecks {
        fn default() -> Self {
            Self {
                address: Default::default(),
                check_regions: Default::default(),
                consecutive_fails: Default::default(),
                consecutive_successes: Default::default(),
                created_on: Default::default(),
                description: Default::default(),
                failure_reason: Default::default(),
                http_config: Default::default(),
                id: Default::default(),
                interval: Default::default(),
                modified_on: Default::default(),
                name: Default::default(),
                retries: Default::default(),
                status: Default::default(),
                suspended: Default::default(),
                tcp_config: Default::default(),
                timeout: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl HealthchecksHealthchecks {
        pub fn builder() -> crate::health::builder::HealthchecksHealthchecks {
            Default::default()
        }
    }

    ///Parameters specific to an HTTP or HTTPS health check.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Parameters specific to an HTTP or HTTPS health check.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "allow_insecure": {
    ///      "description": "Do not validate the certificate when the health
    /// check uses HTTPS.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "expected_body": {
    ///      "description": "A case-insensitive sub-string to look for in the
    /// response body. If this string is not found, the origin will be marked as
    /// unhealthy.",
    ///      "examples": [
    ///        "success"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "expected_codes": {
    ///      "description": "The expected HTTP response codes (e.g. \"200\") or
    /// code ranges (e.g. \"2xx\" for all codes starting with 2) of the health
    /// check.",
    ///      "examples": [
    ///        [
    ///          "2xx",
    ///          "302"
    ///        ]
    ///      ],
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "type": "string"
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "follow_redirects": {
    ///      "description": "Follow redirects if the origin returns a 3xx status
    /// code.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "header": {
    ///      "description": "The HTTP request headers to send in the health
    /// check. It is recommended you set a Host header by default. The
    /// User-Agent header cannot be overridden.",
    ///      "examples": [
    ///        {
    ///          "Host": [
    ///            "example.com"
    ///          ],
    ///          "X-App-ID": [
    ///            "abc123"
    ///          ]
    ///        }
    ///      ],
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "additionalProperties": {
    ///        "type": "array",
    ///        "items": {
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    },
    ///    "method": {
    ///      "description": "The HTTP method to use for the health check.",
    ///      "type": "string",
    ///      "enum": [
    ///        "GET",
    ///        "HEAD"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "path": {
    ///      "description": "The endpoint path to health check against.",
    ///      "examples": [
    ///        "/health"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "port": {
    ///      "description": "Port number to connect to for the health check.
    /// Defaults to 80 if type is HTTP or 443 if type is HTTPS.",
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HealthchecksHttpConfig(pub ::std::option::Option<HealthchecksHttpConfigInner>);

    impl ::std::ops::Deref for HealthchecksHttpConfig {
        type Target = ::std::option::Option<HealthchecksHttpConfigInner>;
        fn deref(&self) -> &::std::option::Option<HealthchecksHttpConfigInner> {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksHttpConfig>
        for ::std::option::Option<HealthchecksHttpConfigInner>
    {
        fn from(value: HealthchecksHttpConfig) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<HealthchecksHttpConfigInner>>
        for HealthchecksHttpConfig
    {
        fn from(value: ::std::option::Option<HealthchecksHttpConfigInner>) -> Self {
            Self(value)
        }
    }

    ///Parameters specific to an HTTP or HTTPS health check.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Parameters specific to an HTTP or HTTPS health check.",
    ///  "type": "object",
    ///  "properties": {
    ///    "allow_insecure": {
    ///      "description": "Do not validate the certificate when the health
    /// check uses HTTPS.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "expected_body": {
    ///      "description": "A case-insensitive sub-string to look for in the
    /// response body. If this string is not found, the origin will be marked as
    /// unhealthy.",
    ///      "examples": [
    ///        "success"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "expected_codes": {
    ///      "description": "The expected HTTP response codes (e.g. \"200\") or
    /// code ranges (e.g. \"2xx\" for all codes starting with 2) of the health
    /// check.",
    ///      "examples": [
    ///        [
    ///          "2xx",
    ///          "302"
    ///        ]
    ///      ],
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "type": "string"
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "follow_redirects": {
    ///      "description": "Follow redirects if the origin returns a 3xx status
    /// code.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "header": {
    ///      "description": "The HTTP request headers to send in the health
    /// check. It is recommended you set a Host header by default. The
    /// User-Agent header cannot be overridden.",
    ///      "examples": [
    ///        {
    ///          "Host": [
    ///            "example.com"
    ///          ],
    ///          "X-App-ID": [
    ///            "abc123"
    ///          ]
    ///        }
    ///      ],
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "additionalProperties": {
    ///        "type": "array",
    ///        "items": {
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    },
    ///    "method": {
    ///      "description": "The HTTP method to use for the health check.",
    ///      "type": "string",
    ///      "enum": [
    ///        "GET",
    ///        "HEAD"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "path": {
    ///      "description": "The endpoint path to health check against.",
    ///      "examples": [
    ///        "/health"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "port": {
    ///      "description": "Port number to connect to for the health check.
    /// Defaults to 80 if type is HTTP or 443 if type is HTTPS.",
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksHttpConfigInner {
        ///Do not validate the certificate when the health check uses HTTPS.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allow_insecure: ::std::option::Option<bool>,
        ///A case-insensitive sub-string to look for in the response body. If
        /// this string is not found, the origin will be marked as unhealthy.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expected_body: ::std::option::Option<::std::string::String>,
        ///The expected HTTP response codes (e.g. "200") or code ranges (e.g.
        /// "2xx" for all codes starting with 2) of the health check.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expected_codes: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
        ///Follow redirects if the origin returns a 3xx status code.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub follow_redirects: ::std::option::Option<bool>,
        ///The HTTP request headers to send in the health check. It is
        /// recommended you set a Host header by default. The User-Agent header
        /// cannot be overridden.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub header: ::std::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                ::std::vec::Vec<::std::string::String>,
            >,
        >,
        ///The HTTP method to use for the health check.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub method: ::std::option::Option<HealthchecksHttpConfigInnerMethod>,
        ///The endpoint path to health check against.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub path: ::std::option::Option<::std::string::String>,
        ///Port number to connect to for the health check. Defaults to 80 if
        /// type is HTTP or 443 if type is HTTPS.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub port: ::std::option::Option<i64>,
    }

    impl ::std::default::Default for HealthchecksHttpConfigInner {
        fn default() -> Self {
            Self {
                allow_insecure: Default::default(),
                expected_body: Default::default(),
                expected_codes: Default::default(),
                follow_redirects: Default::default(),
                header: Default::default(),
                method: Default::default(),
                path: Default::default(),
                port: Default::default(),
            }
        }
    }

    impl HealthchecksHttpConfigInner {
        pub fn builder() -> crate::health::builder::HealthchecksHttpConfigInner {
            Default::default()
        }
    }

    ///`HealthchecksIdResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/healthchecks_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "id": {
    ///              "$ref": "#/components/schemas/healthchecks_identifier"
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
    pub struct HealthchecksIdResponse {
        pub errors: HealthchecksMessages,
        pub messages: HealthchecksMessages,
        pub result: HealthchecksIdResponseResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl HealthchecksIdResponse {
        pub fn builder() -> crate::health::builder::HealthchecksIdResponse {
            Default::default()
        }
    }

    ///`HealthchecksIdResponseResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "id": {
    ///      "$ref": "#/components/schemas/healthchecks_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksIdResponseResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<HealthchecksIdentifier>,
    }

    impl ::std::default::Default for HealthchecksIdResponseResult {
        fn default() -> Self {
            Self {
                id: Default::default(),
            }
        }
    }

    impl HealthchecksIdResponseResult {
        pub fn builder() -> crate::health::builder::HealthchecksIdResponseResult {
            Default::default()
        }
    }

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

    ///The interval between each health check. Shorter intervals may give
    /// quicker notifications if the origin status changes, but will increase
    /// load on the origin as we check from multiple locations.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The interval between each health check. Shorter
    /// intervals may give quicker notifications if the origin status changes,
    /// but will increase load on the origin as we check from multiple
    /// locations.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HealthchecksInterval(pub i64);

    impl ::std::ops::Deref for HealthchecksInterval {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksInterval> for i64 {
        fn from(value: HealthchecksInterval) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for HealthchecksInterval {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for HealthchecksInterval {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for HealthchecksInterval {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for HealthchecksInterval {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for HealthchecksInterval {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`HealthchecksMessages`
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
    pub struct HealthchecksMessages(pub ::std::vec::Vec<HealthchecksMessagesItem>);

    impl ::std::ops::Deref for HealthchecksMessages {
        type Target = ::std::vec::Vec<HealthchecksMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<HealthchecksMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksMessages> for ::std::vec::Vec<HealthchecksMessagesItem> {
        fn from(value: HealthchecksMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<HealthchecksMessagesItem>> for HealthchecksMessages {
        fn from(value: ::std::vec::Vec<HealthchecksMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`HealthchecksMessagesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "uniqueItems": true,
    ///  "required": [
    ///    "code",
    ///    "message"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "type": "integer",
    ///      "minimum": 1000.0
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksMessagesItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl HealthchecksMessagesItem {
        pub fn builder() -> crate::health::builder::HealthchecksMessagesItem {
            Default::default()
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

    ///`HealthchecksResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/healthchecks_api-response-collection"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/healthchecks_healthchecks"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksResponseCollection {
        pub errors: HealthchecksMessages,
        pub messages: HealthchecksMessages,
        pub result: ::std::vec::Vec<HealthchecksHealthchecks>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<HealthchecksResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl HealthchecksResponseCollection {
        pub fn builder() -> crate::health::builder::HealthchecksResponseCollection {
            Default::default()
        }
    }

    ///`HealthchecksResultInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "count": {
    ///      "description": "Total number of results for the requested service",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "page": {
    ///      "description": "Current page within paginated list of results",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "per_page": {
    ///      "description": "Number of results per page of results",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "total_count": {
    ///      "description": "Total results available without any search
    /// parameters",
    ///      "examples": [
    ///        2000
    ///      ],
    ///      "type": "number"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for HealthchecksResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl HealthchecksResultInfo {
        pub fn builder() -> crate::health::builder::HealthchecksResultInfo {
            Default::default()
        }
    }

    ///The number of retries to attempt in case of a timeout before marking the
    /// origin as unhealthy. Retries are attempted immediately.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of retries to attempt in case of a timeout
    /// before marking the origin as unhealthy. Retries are attempted
    /// immediately.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HealthchecksRetries(pub i64);

    impl ::std::ops::Deref for HealthchecksRetries {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksRetries> for i64 {
        fn from(value: HealthchecksRetries) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for HealthchecksRetries {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for HealthchecksRetries {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for HealthchecksRetries {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for HealthchecksRetries {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for HealthchecksRetries {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`HealthchecksSingleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/healthchecks_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/healthchecks_healthchecks"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksSingleResponse {
        pub errors: HealthchecksMessages,
        pub messages: HealthchecksMessages,
        pub result: HealthchecksHealthchecks,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl HealthchecksSingleResponse {
        pub fn builder() -> crate::health::builder::HealthchecksSingleResponse {
            Default::default()
        }
    }

    ///If suspended, no health checks are sent to the origin.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "If suspended, no health checks are sent to the
    /// origin.",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HealthchecksSuspended(pub bool);

    impl ::std::ops::Deref for HealthchecksSuspended {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksSuspended> for bool {
        fn from(value: HealthchecksSuspended) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for HealthchecksSuspended {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for HealthchecksSuspended {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for HealthchecksSuspended {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for HealthchecksSuspended {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for HealthchecksSuspended {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Parameters specific to TCP health check.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Parameters specific to TCP health check.",
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ],
    ///  "properties": {
    ///    "method": {
    ///      "description": "The TCP connection method to use for the health
    /// check.",
    ///      "type": "string",
    ///      "enum": [
    ///        "connection_established"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "port": {
    ///      "description": "Port number to connect to for the health check.
    /// Defaults to 80.",
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HealthchecksTcpConfig(pub ::std::option::Option<HealthchecksTcpConfigInner>);

    impl ::std::ops::Deref for HealthchecksTcpConfig {
        type Target = ::std::option::Option<HealthchecksTcpConfigInner>;
        fn deref(&self) -> &::std::option::Option<HealthchecksTcpConfigInner> {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksTcpConfig>
        for ::std::option::Option<HealthchecksTcpConfigInner>
    {
        fn from(value: HealthchecksTcpConfig) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<HealthchecksTcpConfigInner>>
        for HealthchecksTcpConfig
    {
        fn from(value: ::std::option::Option<HealthchecksTcpConfigInner>) -> Self {
            Self(value)
        }
    }

    ///Parameters specific to TCP health check.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Parameters specific to TCP health check.",
    ///  "type": "object",
    ///  "properties": {
    ///    "method": {
    ///      "description": "The TCP connection method to use for the health
    /// check.",
    ///      "type": "string",
    ///      "enum": [
    ///        "connection_established"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "port": {
    ///      "description": "Port number to connect to for the health check.
    /// Defaults to 80.",
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct HealthchecksTcpConfigInner {
        ///The TCP connection method to use for the health check.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub method: ::std::option::Option<HealthchecksTcpConfigInnerMethod>,
        ///Port number to connect to for the health check. Defaults to 80.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub port: ::std::option::Option<i64>,
    }

    impl ::std::default::Default for HealthchecksTcpConfigInner {
        fn default() -> Self {
            Self {
                method: Default::default(),
                port: Default::default(),
            }
        }
    }

    impl HealthchecksTcpConfigInner {
        pub fn builder() -> crate::health::builder::HealthchecksTcpConfigInner {
            Default::default()
        }
    }

    ///The timeout (in seconds) before marking the health check as failed.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The timeout (in seconds) before marking the health
    /// check as failed.",
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct HealthchecksTimeout(pub i64);

    impl ::std::ops::Deref for HealthchecksTimeout {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksTimeout> for i64 {
        fn from(value: HealthchecksTimeout) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for HealthchecksTimeout {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for HealthchecksTimeout {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for HealthchecksTimeout {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for HealthchecksTimeout {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for HealthchecksTimeout {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`HealthchecksTimestamp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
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
    pub struct HealthchecksTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for HealthchecksTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<HealthchecksTimestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: HealthchecksTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for HealthchecksTimestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for HealthchecksTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for HealthchecksTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for HealthchecksTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for HealthchecksTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
