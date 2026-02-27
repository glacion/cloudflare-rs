use crate::firewall::types::*;

    ///Defines an account identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines an account identifier.",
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
    pub struct FirewallAccountIdentifier(::std::string::String);

    impl ::std::ops::Deref for FirewallAccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallAccountIdentifier> for ::std::string::String {
        fn from(value: FirewallAccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallAccountIdentifier {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallAccountIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallAccountIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallAccountIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallAccountIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallAction`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_mode"
    ///    },
    ///    "response": {
    ///      "$ref": "#/components/schemas/firewall_custom_response"
    ///    },
    ///    "timeout": {
    ///      "$ref": "#/components/schemas/firewall_timeout"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallAction {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mode: ::std::option::Option<FirewallMode>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub response: ::std::option::Option<FirewallCustomResponse>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub timeout: ::std::option::Option<FirewallTimeout>,
    }

    impl ::std::default::Default for FirewallAction {
        fn default() -> Self {
            Self {
                mode: Default::default(),
                response: Default::default(),
                timeout: Default::default(),
            }
        }
    }

    impl FirewallAction {
        pub fn builder() -> crate::firewall::builder::FirewallAction {
            Default::default()
        }
    }

    ///`FirewallAnomalyPackage`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Anomaly detection WAF package (OWASP)",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_package_definition"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "action_mode": {
    ///          "$ref": "#/components/schemas/firewall_action_mode"
    ///        },
    ///        "description": {
    ///          "$ref": "#/components/schemas/firewall_anomaly_description"
    ///        },
    ///        "detection_mode": {
    ///          "$ref": "#/components/schemas/firewall_anomaly_detection_mode"
    ///        },
    ///        "name": {
    ///          "$ref": "#/components/schemas/firewall_anomaly_name"
    ///        },
    ///        "sensitivity": {
    ///          "$ref": "#/components/schemas/firewall_sensitivity"
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "required": [
    ///    "action_mode",
    ///    "description",
    ///    "detection_mode",
    ///    "id",
    ///    "name",
    ///    "sensitivity",
    ///    "zone_id"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallAnomalyPackage {
        pub action_mode: FirewallActionMode,
        pub description: FirewallAnomalyDescription,
        pub detection_mode: FirewallDetectionMode,
        pub id: FirewallIdentifier,
        pub name: FirewallAnomalyName,
        pub sensitivity: FirewallSensitivity,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<FirewallStatus>,
        pub zone_id: FirewallIdentifier,
    }

    impl FirewallAnomalyPackage {
        pub fn builder() -> crate::firewall::builder::FirewallAnomalyPackage {
            Default::default()
        }
    }

    ///`FirewallApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": [
    ///            "array",
    ///            "null"
    ///          ],
    ///          "items": {
    ///            "type": "object"
    ///          }
    ///        },
    ///        "result_info": {
    ///          "$ref": "#/components/schemas/firewall_result_info"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallApiResponseCollection {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallApiResponseCollection {
        pub fn builder() -> crate::firewall::builder::FirewallApiResponseCollection {
            Default::default()
        }
    }

    ///`FirewallApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/firewall_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/firewall_messages"
    ///    },
    ///    "result": {
    ///      "anyOf": [
    ///        {
    ///          "type": "object"
    ///        },
    ///        {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object"
    ///          }
    ///        },
    ///        {
    ///          "type": "string"
    ///        }
    ///      ]
    ///    },
    ///    "success": {
    ///      "description": "Defines whether the API call was successful.",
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
    pub struct FirewallApiResponseCommon {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallApiResponseCommonResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallApiResponseCommon {
        pub fn builder() -> crate::firewall::builder::FirewallApiResponseCommon {
            Default::default()
        }
    }

    ///`FirewallApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/firewall_messages"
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
    ///          "$ref": "#/components/schemas/firewall_messages"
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
    ///      "description": "Defines whether the API call was successful.",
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
    pub struct FirewallApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<FirewallApiResponseCommonFailureErrorsItem>,
        pub messages: FirewallMessages,
        pub result: (),
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallApiResponseCommonFailure {
        pub fn builder() -> crate::firewall::builder::FirewallApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`FirewallApiResponseCommonFailureErrorsItem`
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
    pub struct FirewallApiResponseCommonFailureErrorsItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl FirewallApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::firewall::builder::FirewallApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`FirewallApiResponseCommonResult`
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
    ///      "items": {
    ///        "type": "object"
    ///      }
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
    pub enum FirewallApiResponseCommonResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>),
        String(::std::string::String),
    }

    ///`FirewallApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "anyOf": [
    ///            {
    ///              "type": [
    ///                "object",
    ///                "null"
    ///              ]
    ///            },
    ///            {
    ///              "type": [
    ///                "string",
    ///                "null"
    ///              ]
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
    pub struct FirewallApiResponseSingle {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallApiResponseSingleResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallApiResponseSingle {
        pub fn builder() -> crate::firewall::builder::FirewallApiResponseSingle {
            Default::default()
        }
    }

    ///`FirewallApiResponseSingleId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": [
    ///            "object",
    ///            "null"
    ///          ],
    ///          "required": [
    ///            "id"
    ///          ],
    ///          "properties": {
    ///            "id": {
    ///              "$ref": "#/components/schemas/firewall_identifier"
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
    pub struct FirewallApiResponseSingleId {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallApiResponseSingleIdResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallApiResponseSingleId {
        pub fn builder() -> crate::firewall::builder::FirewallApiResponseSingleId {
            Default::default()
        }
    }

    ///`FirewallApiResponseSingleIdResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "required": [
    ///        "id"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "$ref": "#/components/schemas/firewall_identifier"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object"
    ///    },
    ///    {
    ///      "not": {
    ///        "type": "array",
    ///        "items": {
    ///          "type": "object"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "not": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallApiResponseSingleIdResult {
        pub id: FirewallIdentifier,
    }

    impl FirewallApiResponseSingleIdResult {
        pub fn builder() -> crate::firewall::builder::FirewallApiResponseSingleIdResult {
            Default::default()
        }
    }

    ///`FirewallApiResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "allOf": [
    ///        {
    ///          "anyOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "object"
    ///              }
    ///            },
    ///            {
    ///              "type": "string"
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "type": [
    ///            "object",
    ///            "null"
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "type": [
    ///              "string",
    ///              "null"
    ///            ]
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "anyOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "type": "array",
    ///              "items": {
    ///                "type": "object"
    ///              }
    ///            },
    ///            {
    ///              "type": "string"
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "type": [
    ///              "object",
    ///              "null"
    ///            ]
    ///          }
    ///        }
    ///      ]
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum FirewallApiResponseSingleResult {
        Variant0(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Variant1(::std::string::String),
    }

    ///`FirewallAsnConfiguration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "An ASN configuration.",
    ///  "type": "object",
    ///  "properties": {
    ///    "target": {
    ///      "description": "The configuration target. You must set the target
    /// to `asn` when specifying an Autonomous System Number (ASN) in the
    /// rule.",
    ///      "examples": [
    ///        "asn"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "asn"
    ///      ]
    ///    },
    ///    "value": {
    ///      "description": "The AS number to match.",
    ///      "examples": [
    ///        "AS12345"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallAsnConfiguration {
        ///The configuration target. You must set the target to `asn` when
        /// specifying an Autonomous System Number (ASN) in the rule.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<FirewallAsnConfigurationTarget>,
        ///The AS number to match.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallAsnConfiguration {
        fn default() -> Self {
            Self {
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallAsnConfiguration {
        pub fn builder() -> crate::firewall::builder::FirewallAsnConfiguration {
            Default::default()
        }
    }

    ///The response body to return. The value must conform to the configured
    /// content type.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The response body to return. The value must conform to
    /// the configured content type.",
    ///  "examples": [
    ///    "<error>This request has been rate-limited.</error>"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 10240
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallBody(::std::string::String);

    impl ::std::ops::Deref for FirewallBody {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallBody> for ::std::string::String {
        fn from(value: FirewallBody) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallBody {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 10240usize {
                return Err("longer than 10240 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallBody {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallBody {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallBody {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallBody {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Criteria specifying when the current rate limit should be bypassed. You
    /// can specify that the rate limit should not apply to one or more URLs.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Criteria specifying when the current rate limit should
    /// be bypassed. You can specify that the rate limit should not apply to one
    /// or more URLs.",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "properties": {
    ///      "name": {
    ///        "examples": [
    ///          "url"
    ///        ],
    ///        "type": "string",
    ///        "enum": [
    ///          "url"
    ///        ]
    ///      },
    ///      "value": {
    ///        "description": "The URL to bypass.",
    ///        "examples": [
    ///          "api.example.com/*"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallBypass(pub ::std::vec::Vec<FirewallBypassItem>);

    impl ::std::ops::Deref for FirewallBypass {
        type Target = ::std::vec::Vec<FirewallBypassItem>;
        fn deref(&self) -> &::std::vec::Vec<FirewallBypassItem> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallBypass> for ::std::vec::Vec<FirewallBypassItem> {
        fn from(value: FirewallBypass) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<FirewallBypassItem>> for FirewallBypass {
        fn from(value: ::std::vec::Vec<FirewallBypassItem>) -> Self {
            Self(value)
        }
    }

    ///`FirewallBypassItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "name": {
    ///      "examples": [
    ///        "url"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "url"
    ///      ]
    ///    },
    ///    "value": {
    ///      "description": "The URL to bypass.",
    ///      "examples": [
    ///        "api.example.com/*"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallBypassItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<FirewallBypassItemName>,
        ///The URL to bypass.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallBypassItem {
        fn default() -> Self {
            Self {
                name: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallBypassItem {
        pub fn builder() -> crate::firewall::builder::FirewallBypassItem {
            Default::default()
        }
    }

    ///`FirewallCidrConfiguration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "An IP address range configuration.",
    ///  "type": "object",
    ///  "properties": {
    ///    "target": {
    ///      "description": "The configuration target. You must set the target
    /// to `ip_range` when specifying an IP address range in the rule.",
    ///      "examples": [
    ///        "ip_range"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "ip_range"
    ///      ]
    ///    },
    ///    "value": {
    ///      "description": "The IP address range to match. You can only use
    /// prefix lengths `/16` and `/24` for IPv4 ranges, and prefix lengths
    /// `/32`, `/48`, and `/64` for IPv6 ranges.",
    ///      "examples": [
    ///        "198.51.100.4/16"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallCidrConfiguration {
        ///The configuration target. You must set the target to `ip_range` when
        /// specifying an IP address range in the rule.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<FirewallCidrConfigurationTarget>,
        ///The IP address range to match. You can only use prefix lengths `/16`
        /// and `/24` for IPv4 ranges, and prefix lengths `/32`, `/48`, and
        /// `/64` for IPv6 ranges.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallCidrConfiguration {
        fn default() -> Self {
            Self {
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallCidrConfiguration {
        pub fn builder() -> crate::firewall::builder::FirewallCidrConfiguration {
            Default::default()
        }
    }

    ///The action to perform when the rule matches.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The action to perform when the rule matches.",
    ///  "examples": [
    ///    "execute"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^[a-z_]+$"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallComponentsSchemasAction(::std::string::String);

    impl ::std::ops::Deref for FirewallComponentsSchemasAction {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallComponentsSchemasAction> for ::std::string::String {
        fn from(value: FirewallComponentsSchemasAction) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallComponentsSchemasAction {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[a-z_]+$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-z_]+$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallComponentsSchemasAction {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallComponentsSchemasAction {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallComponentsSchemasAction {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallComponentsSchemasAction {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///An informative summary of the current URI-based WAF override.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An informative summary of the current URI-based WAF
    /// override.",
    ///  "examples": [
    ///    "Enable Cloudflare Magento ruleset for shop.example.com"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallComponentsSchemasDescription(
        pub ::std::option::Option<FirewallComponentsSchemasDescriptionInner>,
    );

    impl ::std::ops::Deref for FirewallComponentsSchemasDescription {
        type Target = ::std::option::Option<FirewallComponentsSchemasDescriptionInner>;
        fn deref(&self) -> &::std::option::Option<FirewallComponentsSchemasDescriptionInner> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallComponentsSchemasDescription>
        for ::std::option::Option<FirewallComponentsSchemasDescriptionInner>
    {
        fn from(value: FirewallComponentsSchemasDescription) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::option::Option<FirewallComponentsSchemasDescriptionInner>>
        for FirewallComponentsSchemasDescription
    {
        fn from(value: ::std::option::Option<FirewallComponentsSchemasDescriptionInner>) -> Self {
            Self(value)
        }
    }

    ///An informative summary of the current URI-based WAF override.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An informative summary of the current URI-based WAF
    /// override.",
    ///  "examples": [
    ///    "Enable Cloudflare Magento ruleset for shop.example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallComponentsSchemasDescriptionInner(::std::string::String);

    impl ::std::ops::Deref for FirewallComponentsSchemasDescriptionInner {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallComponentsSchemasDescriptionInner> for ::std::string::String {
        fn from(value: FirewallComponentsSchemasDescriptionInner) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallComponentsSchemasDescriptionInner {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallComponentsSchemasDescriptionInner {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallComponentsSchemasDescriptionInner {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallComponentsSchemasDescriptionInner {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallComponentsSchemasDescriptionInner {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The unique identifier of the resource.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier of the resource.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "de677e5818985db1285d0e80225f06e5"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallComponentsSchemasIdentifier(::std::string::String);

    impl ::std::ops::Deref for FirewallComponentsSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallComponentsSchemasIdentifier> for ::std::string::String {
        fn from(value: FirewallComponentsSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallComponentsSchemasIdentifier {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallComponentsSchemasIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallComponentsSchemasIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallComponentsSchemasIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallComponentsSchemasIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///When true, indicates that the firewall rule is currently paused.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When true, indicates that the firewall rule is
    /// currently paused.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallComponentsSchemasPaused(pub bool);

    impl ::std::ops::Deref for FirewallComponentsSchemasPaused {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallComponentsSchemasPaused> for bool {
        fn from(value: FirewallComponentsSchemasPaused) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for FirewallComponentsSchemasPaused {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallComponentsSchemasPaused {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallComponentsSchemasPaused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallComponentsSchemasPaused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallComponentsSchemasPaused {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallComponentsSchemasPriority`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The priority of the rule. Optional value used to define
    /// the processing order. A lower number indicates a higher priority. If not
    /// provided, rules with a defined priority will be processed before rules
    /// without a priority.",
    ///  "examples": [
    ///    50
    ///  ],
    ///  "type": "number",
    ///  "maximum": 2147483647.0,
    ///  "minimum": 0.0
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallComponentsSchemasPriority(pub f64);

    impl ::std::ops::Deref for FirewallComponentsSchemasPriority {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallComponentsSchemasPriority> for f64 {
        fn from(value: FirewallComponentsSchemasPriority) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for FirewallComponentsSchemasPriority {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallComponentsSchemasPriority {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallComponentsSchemasPriority {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallComponentsSchemasPriority {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallComponentsSchemasPriority {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The unique identifier of the User Agent Blocking rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier of the User Agent Blocking
    /// rule.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "372e67954025e0ba6aaa6d586b9e0b59"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallComponentsUaRuleId(::std::string::String);

    impl ::std::ops::Deref for FirewallComponentsUaRuleId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallComponentsUaRuleId> for ::std::string::String {
        fn from(value: FirewallComponentsUaRuleId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallComponentsUaRuleId {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallComponentsUaRuleId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallComponentsUaRuleId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallComponentsUaRuleId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallComponentsUaRuleId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The rule configuration.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The rule configuration.",
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_ip_configuration"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_ipv6_configuration"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_cidr_configuration"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_asn_configuration"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_country_configuration"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum FirewallConfiguration {
        IpConfiguration(FirewallIpConfiguration),
        Ipv6Configuration(FirewallIpv6Configuration),
        CidrConfiguration(FirewallCidrConfiguration),
        AsnConfiguration(FirewallAsnConfiguration),
        CountryConfiguration(FirewallCountryConfiguration),
    }

    impl ::std::convert::From<FirewallIpConfiguration> for FirewallConfiguration {
        fn from(value: FirewallIpConfiguration) -> Self {
            Self::IpConfiguration(value)
        }
    }

    impl ::std::convert::From<FirewallIpv6Configuration> for FirewallConfiguration {
        fn from(value: FirewallIpv6Configuration) -> Self {
            Self::Ipv6Configuration(value)
        }
    }

    impl ::std::convert::From<FirewallCidrConfiguration> for FirewallConfiguration {
        fn from(value: FirewallCidrConfiguration) -> Self {
            Self::CidrConfiguration(value)
        }
    }

    impl ::std::convert::From<FirewallAsnConfiguration> for FirewallConfiguration {
        fn from(value: FirewallAsnConfiguration) -> Self {
            Self::AsnConfiguration(value)
        }
    }

    impl ::std::convert::From<FirewallCountryConfiguration> for FirewallConfiguration {
        fn from(value: FirewallCountryConfiguration) -> Self {
            Self::CountryConfiguration(value)
        }
    }

    ///A list of IP addresses or CIDR ranges that will be allowed to access the
    /// URLs specified in the Zone Lockdown rule. You can include any number of
    /// `ip` or `ip_range` configurations.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A list of IP addresses or CIDR ranges that will be
    /// allowed to access the URLs specified in the Zone Lockdown rule. You can
    /// include any number of `ip` or `ip_range` configurations.",
    ///  "type": "array",
    ///  "items": {
    ///    "anyOf": [
    ///      {
    ///        "$ref": "#/components/schemas/firewall_schemas-ip_configuration"
    ///      },
    ///      {
    ///        "$ref":
    /// "#/components/schemas/firewall_schemas-cidr_configuration"
    ///      }
    ///    ]
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallConfigurations(pub ::std::vec::Vec<FirewallConfigurationsItem>);

    impl ::std::ops::Deref for FirewallConfigurations {
        type Target = ::std::vec::Vec<FirewallConfigurationsItem>;
        fn deref(&self) -> &::std::vec::Vec<FirewallConfigurationsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallConfigurations> for ::std::vec::Vec<FirewallConfigurationsItem> {
        fn from(value: FirewallConfigurations) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<FirewallConfigurationsItem>> for FirewallConfigurations {
        fn from(value: ::std::vec::Vec<FirewallConfigurationsItem>) -> Self {
            Self(value)
        }
    }

    ///`FirewallConfigurationsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_schemas-ip_configuration"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_schemas-cidr_configuration"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallConfigurationsItem {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<FirewallSchemasIpConfiguration>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<FirewallSchemasCidrConfiguration>,
    }

    impl ::std::default::Default for FirewallConfigurationsItem {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl FirewallConfigurationsItem {
        pub fn builder() -> crate::firewall::builder::FirewallConfigurationsItem {
            Default::default()
        }
    }

    ///The content type of the body. Must be one of the following:
    /// `text/plain`, `text/xml`, or `application/json`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The content type of the body. Must be one of the
    /// following: `text/plain`, `text/xml`, or `application/json`.",
    ///  "examples": [
    ///    "text/xml"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 50,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallContentType(::std::string::String);

    impl ::std::ops::Deref for FirewallContentType {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallContentType> for ::std::string::String {
        fn from(value: FirewallContentType) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallContentType {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 50usize {
                return Err("longer than 50 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallContentType {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallContentType {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallContentType {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallContentType {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallCountryConfiguration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "A country configuration.",
    ///  "type": "object",
    ///  "properties": {
    ///    "target": {
    ///      "description": "The configuration target. You must set the target
    /// to `country` when specifying a country code in the rule.",
    ///      "examples": [
    ///        "country"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "country"
    ///      ]
    ///    },
    ///    "value": {
    ///      "description": "The two-letter ISO-3166-1 alpha-2 code to match. For more information, refer to [IP Access rules: Parameters](https://developers.cloudflare.com/waf/tools/ip-access-rules/parameters/#country).",
    ///      "examples": [
    ///        "US"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallCountryConfiguration {
        ///The configuration target. You must set the target to `country` when
        /// specifying a country code in the rule.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<FirewallCountryConfigurationTarget>,
        ///The two-letter ISO-3166-1 alpha-2 code to match. For more information, refer to [IP Access rules: Parameters](https://developers.cloudflare.com/waf/tools/ip-access-rules/parameters/#country).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallCountryConfiguration {
        fn default() -> Self {
            Self {
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallCountryConfiguration {
        pub fn builder() -> crate::firewall::builder::FirewallCountryConfiguration {
            Default::default()
        }
    }

    ///The timestamp of when the rule was created.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The timestamp of when the rule was created.",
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
    pub struct FirewallCreatedOn(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for FirewallCreatedOn {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallCreatedOn> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: FirewallCreatedOn) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for FirewallCreatedOn {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallCreatedOn {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallCreatedOn {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallCreatedOn {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallCreatedOn {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallCustomResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "body": {
    ///      "$ref": "#/components/schemas/firewall_body"
    ///    },
    ///    "content_type": {
    ///      "$ref": "#/components/schemas/firewall_content_type"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallCustomResponse {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub body: ::std::option::Option<FirewallBody>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub content_type: ::std::option::Option<FirewallContentType>,
    }

    impl ::std::default::Default for FirewallCustomResponse {
        fn default() -> Self {
            Self {
                body: Default::default(),
                content_type: Default::default(),
            }
        }
    }

    impl FirewallCustomResponse {
        pub fn builder() -> crate::firewall::builder::FirewallCustomResponse {
            Default::default()
        }
    }

    ///When true, indicates that Cloudflare should also delete the associated
    /// filter if there are no other firewall rules referencing the filter.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When true, indicates that Cloudflare should also delete
    /// the associated filter if there are no other firewall rules referencing
    /// the filter.",
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallDeleteFilterIfUnused(pub bool);

    impl ::std::ops::Deref for FirewallDeleteFilterIfUnused {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallDeleteFilterIfUnused> for bool {
        fn from(value: FirewallDeleteFilterIfUnused) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for FirewallDeleteFilterIfUnused {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallDeleteFilterIfUnused {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallDeleteFilterIfUnused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallDeleteFilterIfUnused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallDeleteFilterIfUnused {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///When true, indicates that the firewall rule was deleted.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When true, indicates that the firewall rule was
    /// deleted.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallDeleted(pub bool);

    impl ::std::ops::Deref for FirewallDeleted {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallDeleted> for bool {
        fn from(value: FirewallDeleted) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for FirewallDeleted {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallDeleted {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallDeleted {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallDeleted {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallDeleted {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallDeletedFilter`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "deleted",
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "deleted": {
    ///      "$ref": "#/components/schemas/firewall_deleted"
    ///    },
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_filters_components-schemas-id"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct FirewallDeletedFilter {
        pub deleted: FirewallDeleted,
        pub id: FirewallFiltersComponentsSchemasId,
    }

    impl FirewallDeletedFilter {
        pub fn builder() -> crate::firewall::builder::FirewallDeletedFilter {
            Default::default()
        }
    }

    ///An informative summary of the rule. This value is sanitized and any tags
    /// will be removed.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An informative summary of the rule. This value is
    /// sanitized and any tags will be removed.",
    ///  "examples": [
    ///    "Prevent multiple login failures to mitigate brute force attacks"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallDescription(::std::string::String);

    impl ::std::ops::Deref for FirewallDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallDescription> for ::std::string::String {
        fn from(value: FirewallDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallDescription {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallDescription {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallDescription {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallDescription {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///When true, indicates that the rate limit is currently disabled.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When true, indicates that the rate limit is currently
    /// disabled.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallDisabled(pub bool);

    impl ::std::ops::Deref for FirewallDisabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallDisabled> for bool {
        fn from(value: FirewallDisabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for FirewallDisabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallDisabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallDisabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallDisabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallDisabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The contact email address of the user.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The contact email address of the user.",
    ///  "examples": [
    ///    "user@example.com"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 90
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallEmail(::std::string::String);

    impl ::std::ops::Deref for FirewallEmail {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallEmail> for ::std::string::String {
        fn from(value: FirewallEmail) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallEmail {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 90usize {
                return Err("longer than 90 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallEmail {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallEmail {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallEmail {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallEmail {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Whether the rule should be executed.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Whether the rule should be executed.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallEnabled(pub bool);

    impl ::std::ops::Deref for FirewallEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallEnabled> for bool {
        fn from(value: FirewallEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for FirewallEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallFilter`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/firewall_filters_components-schemas-description"
    ///    },
    ///    "expression": {
    ///      "$ref": "#/components/schemas/firewall_expression"
    ///    },
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_filters_components-schemas-id"
    ///    },
    ///    "paused": {
    ///      "$ref":
    /// "#/components/schemas/firewall_filters_components-schemas-paused"
    ///    },
    ///    "ref": {
    ///      "$ref": "#/components/schemas/firewall_schemas-ref"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct FirewallFilter {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<FirewallFiltersComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expression: ::std::option::Option<FirewallExpression>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallFiltersComponentsSchemasId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub paused: ::std::option::Option<FirewallFiltersComponentsSchemasPaused>,
        #[serde(
            rename = "ref",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub ref_: ::std::option::Option<FirewallSchemasRef>,
    }

    impl ::std::default::Default for FirewallFilter {
        fn default() -> Self {
            Self {
                description: Default::default(),
                expression: Default::default(),
                id: Default::default(),
                paused: Default::default(),
                ref_: Default::default(),
            }
        }
    }

    impl FirewallFilter {
        pub fn builder() -> crate::firewall::builder::FirewallFilter {
            Default::default()
        }
    }

    ///`FirewallFilterDeleteResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "object",
    ///            "properties": {
    ///              "id": {
    ///                "$ref":
    /// "#/components/schemas/firewall_filters_components-schemas-id"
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
    pub struct FirewallFilterDeleteResponseCollection {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<FirewallFilterDeleteResponseCollectionResultItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallFilterDeleteResponseCollection {
        pub fn builder() -> crate::firewall::builder::FirewallFilterDeleteResponseCollection {
            Default::default()
        }
    }

    ///`FirewallFilterDeleteResponseCollectionResultItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_filters_components-schemas-id"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterDeleteResponseCollectionResultItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallFiltersComponentsSchemasId>,
    }

    impl ::std::default::Default for FirewallFilterDeleteResponseCollectionResultItem {
        fn default() -> Self {
            Self {
                id: Default::default(),
            }
        }
    }

    impl FirewallFilterDeleteResponseCollectionResultItem {
        pub fn builder() -> crate::firewall::builder::FirewallFilterDeleteResponseCollectionResultItem {
            Default::default()
        }
    }

    ///`FirewallFilterDeleteResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "required": [
    ///            "id"
    ///          ],
    ///          "properties": {
    ///            "id": {
    ///              "$ref":
    /// "#/components/schemas/firewall_filters_components-schemas-id"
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
    pub struct FirewallFilterDeleteResponseSingle {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallFilterDeleteResponseSingleResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallFilterDeleteResponseSingle {
        pub fn builder() -> crate::firewall::builder::FirewallFilterDeleteResponseSingle {
            Default::default()
        }
    }

    ///`FirewallFilterDeleteResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_filters_components-schemas-id"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterDeleteResponseSingleResult {
        pub id: FirewallFiltersComponentsSchemasId,
    }

    impl FirewallFilterDeleteResponseSingleResult {
        pub fn builder() -> crate::firewall::builder::FirewallFilterDeleteResponseSingleResult {
            Default::default()
        }
    }

    ///`FirewallFilterResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/firewall_filter"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterResponseCollection {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<FirewallFilter>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallFilterResponseCollection {
        pub fn builder() -> crate::firewall::builder::FirewallFilterResponseCollection {
            Default::default()
        }
    }

    ///`FirewallFilterResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/firewall_filter"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterResponseSingle {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallFilter,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallFilterResponseSingle {
        pub fn builder() -> crate::firewall::builder::FirewallFilterResponseSingle {
            Default::default()
        }
    }

    ///`FirewallFilterRuleBase`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/firewall_schemas-action"
    ///    },
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/
    /// firewall_firewall-rules_components-schemas-description"
    ///    },
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_firewall-rules_components-schemas-id"
    ///    },
    ///    "paused": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-paused"
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-priority"
    ///    },
    ///    "products": {
    ///      "$ref": "#/components/schemas/firewall_products"
    ///    },
    ///    "ref": {
    ///      "$ref": "#/components/schemas/firewall_ref"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterRuleBase {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub action: ::std::option::Option<FirewallSchemasAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<FirewallFirewallRulesComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallFirewallRulesComponentsSchemasId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub paused: ::std::option::Option<FirewallComponentsSchemasPaused>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<FirewallComponentsSchemasPriority>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub products: ::std::option::Option<FirewallProducts>,
        #[serde(
            rename = "ref",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub ref_: ::std::option::Option<FirewallRef>,
    }

    impl ::std::default::Default for FirewallFilterRuleBase {
        fn default() -> Self {
            Self {
                action: Default::default(),
                description: Default::default(),
                id: Default::default(),
                paused: Default::default(),
                priority: Default::default(),
                products: Default::default(),
                ref_: Default::default(),
            }
        }
    }

    impl FirewallFilterRuleBase {
        pub fn builder() -> crate::firewall::builder::FirewallFilterRuleBase {
            Default::default()
        }
    }

    ///`FirewallFilterRuleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_filter-rule-base"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "filter": {
    ///          "oneOf": [
    ///            {
    ///              "$ref": "#/components/schemas/firewall_filter"
    ///            },
    ///            {
    ///              "$ref": "#/components/schemas/firewall_deleted-filter"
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
    pub struct FirewallFilterRuleResponse {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub action: ::std::option::Option<FirewallSchemasAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<FirewallFirewallRulesComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filter: ::std::option::Option<FirewallFilterRuleResponseFilter>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallFirewallRulesComponentsSchemasId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub paused: ::std::option::Option<FirewallComponentsSchemasPaused>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<FirewallComponentsSchemasPriority>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub products: ::std::option::Option<FirewallProducts>,
        #[serde(
            rename = "ref",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub ref_: ::std::option::Option<FirewallRef>,
    }

    impl ::std::default::Default for FirewallFilterRuleResponse {
        fn default() -> Self {
            Self {
                action: Default::default(),
                description: Default::default(),
                filter: Default::default(),
                id: Default::default(),
                paused: Default::default(),
                priority: Default::default(),
                products: Default::default(),
                ref_: Default::default(),
            }
        }
    }

    impl FirewallFilterRuleResponse {
        pub fn builder() -> crate::firewall::builder::FirewallFilterRuleResponse {
            Default::default()
        }
    }

    ///`FirewallFilterRuleResponseFilter`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_filter"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_deleted-filter"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum FirewallFilterRuleResponseFilter {
        Filter(FirewallFilter),
        DeletedFilter(FirewallDeletedFilter),
    }

    impl ::std::convert::From<FirewallFilter> for FirewallFilterRuleResponseFilter {
        fn from(value: FirewallFilter) -> Self {
            Self::Filter(value)
        }
    }

    impl ::std::convert::From<FirewallDeletedFilter> for FirewallFilterRuleResponseFilter {
        fn from(value: FirewallDeletedFilter) -> Self {
            Self::DeletedFilter(value)
        }
    }

    ///`FirewallFilterRuleUpdateRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_filter"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "id": {
    ///          "allOf": [
    ///            {
    ///              "$ref":
    /// "#/components/schemas/firewall_filters_components-schemas-id"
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
    #[serde(transparent)]
    pub struct FirewallFilterRuleUpdateRequest(pub FirewallFilter);

    impl ::std::ops::Deref for FirewallFilterRuleUpdateRequest {
        type Target = FirewallFilter;
        fn deref(&self) -> &FirewallFilter {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallFilterRuleUpdateRequest> for FirewallFilter {
        fn from(value: FirewallFilterRuleUpdateRequest) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<FirewallFilter> for FirewallFilterRuleUpdateRequest {
        fn from(value: FirewallFilter) -> Self {
            Self(value)
        }
    }

    ///`FirewallFilterRulesResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/firewall_filter-rule-response"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterRulesResponseCollection {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<FirewallFilterRulesResponseCollectionResultItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallFilterRulesResponseCollection {
        pub fn builder() -> crate::firewall::builder::FirewallFilterRulesResponseCollection {
            Default::default()
        }
    }

    ///`FirewallFilterRulesResponseCollectionDelete`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/firewall_filter-rule-response"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterRulesResponseCollectionDelete {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<FirewallFilterRulesResponseCollectionDeleteResultItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallFilterRulesResponseCollectionDelete {
        pub fn builder() -> crate::firewall::builder::FirewallFilterRulesResponseCollectionDelete {
            Default::default()
        }
    }

    ///`FirewallFilterRulesResponseCollectionDeleteResultItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/firewall_schemas-action"
    ///    },
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/
    /// firewall_firewall-rules_components-schemas-description"
    ///    },
    ///    "filter": {
    ///      "oneOf": [
    ///        {
    ///          "$ref": "#/components/schemas/firewall_filter"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/firewall_deleted-filter"
    ///        }
    ///      ]
    ///    },
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_firewall-rules_components-schemas-id"
    ///    },
    ///    "paused": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-paused"
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-priority"
    ///    },
    ///    "products": {
    ///      "$ref": "#/components/schemas/firewall_products"
    ///    },
    ///    "ref": {
    ///      "$ref": "#/components/schemas/firewall_ref"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterRulesResponseCollectionDeleteResultItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub action: ::std::option::Option<FirewallSchemasAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<FirewallFirewallRulesComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filter:
            ::std::option::Option<FirewallFilterRulesResponseCollectionDeleteResultItemFilter>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallFirewallRulesComponentsSchemasId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub paused: ::std::option::Option<FirewallComponentsSchemasPaused>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<FirewallComponentsSchemasPriority>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub products: ::std::option::Option<FirewallProducts>,
        #[serde(
            rename = "ref",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub ref_: ::std::option::Option<FirewallRef>,
    }

    impl ::std::default::Default for FirewallFilterRulesResponseCollectionDeleteResultItem {
        fn default() -> Self {
            Self {
                action: Default::default(),
                description: Default::default(),
                filter: Default::default(),
                id: Default::default(),
                paused: Default::default(),
                priority: Default::default(),
                products: Default::default(),
                ref_: Default::default(),
            }
        }
    }

    impl FirewallFilterRulesResponseCollectionDeleteResultItem {
        pub fn builder() -> crate::firewall::builder::FirewallFilterRulesResponseCollectionDeleteResultItem {
            Default::default()
        }
    }

    ///`FirewallFilterRulesResponseCollectionDeleteResultItemFilter`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_filter"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_deleted-filter"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum FirewallFilterRulesResponseCollectionDeleteResultItemFilter {
        Filter(FirewallFilter),
        DeletedFilter(FirewallDeletedFilter),
    }

    impl ::std::convert::From<FirewallFilter>
        for FirewallFilterRulesResponseCollectionDeleteResultItemFilter
    {
        fn from(value: FirewallFilter) -> Self {
            Self::Filter(value)
        }
    }

    impl ::std::convert::From<FirewallDeletedFilter>
        for FirewallFilterRulesResponseCollectionDeleteResultItemFilter
    {
        fn from(value: FirewallDeletedFilter) -> Self {
            Self::DeletedFilter(value)
        }
    }

    ///`FirewallFilterRulesResponseCollectionResultItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/firewall_schemas-action"
    ///    },
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/
    /// firewall_firewall-rules_components-schemas-description"
    ///    },
    ///    "filter": {
    ///      "oneOf": [
    ///        {
    ///          "$ref": "#/components/schemas/firewall_filter"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/firewall_deleted-filter"
    ///        }
    ///      ]
    ///    },
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_firewall-rules_components-schemas-id"
    ///    },
    ///    "paused": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-paused"
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-priority"
    ///    },
    ///    "products": {
    ///      "$ref": "#/components/schemas/firewall_products"
    ///    },
    ///    "ref": {
    ///      "$ref": "#/components/schemas/firewall_ref"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterRulesResponseCollectionResultItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub action: ::std::option::Option<FirewallSchemasAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<FirewallFirewallRulesComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filter: ::std::option::Option<FirewallFilterRulesResponseCollectionResultItemFilter>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallFirewallRulesComponentsSchemasId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub paused: ::std::option::Option<FirewallComponentsSchemasPaused>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<FirewallComponentsSchemasPriority>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub products: ::std::option::Option<FirewallProducts>,
        #[serde(
            rename = "ref",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub ref_: ::std::option::Option<FirewallRef>,
    }

    impl ::std::default::Default for FirewallFilterRulesResponseCollectionResultItem {
        fn default() -> Self {
            Self {
                action: Default::default(),
                description: Default::default(),
                filter: Default::default(),
                id: Default::default(),
                paused: Default::default(),
                priority: Default::default(),
                products: Default::default(),
                ref_: Default::default(),
            }
        }
    }

    impl FirewallFilterRulesResponseCollectionResultItem {
        pub fn builder() -> crate::firewall::builder::FirewallFilterRulesResponseCollectionResultItem {
            Default::default()
        }
    }

    ///`FirewallFilterRulesResponseCollectionResultItemFilter`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_filter"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_deleted-filter"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum FirewallFilterRulesResponseCollectionResultItemFilter {
        Filter(FirewallFilter),
        DeletedFilter(FirewallDeletedFilter),
    }

    impl ::std::convert::From<FirewallFilter>
        for FirewallFilterRulesResponseCollectionResultItemFilter
    {
        fn from(value: FirewallFilter) -> Self {
            Self::Filter(value)
        }
    }

    impl ::std::convert::From<FirewallDeletedFilter>
        for FirewallFilterRulesResponseCollectionResultItemFilter
    {
        fn from(value: FirewallDeletedFilter) -> Self {
            Self::DeletedFilter(value)
        }
    }

    ///`FirewallFilterRulesSingleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/firewall_filter-rule-response"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterRulesSingleResponse {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallFilterRulesSingleResponseResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallFilterRulesSingleResponse {
        pub fn builder() -> crate::firewall::builder::FirewallFilterRulesSingleResponse {
            Default::default()
        }
    }

    ///`FirewallFilterRulesSingleResponseDelete`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/firewall_filter-rule-response"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterRulesSingleResponseDelete {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallFilterRulesSingleResponseDeleteResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallFilterRulesSingleResponseDelete {
        pub fn builder() -> crate::firewall::builder::FirewallFilterRulesSingleResponseDelete {
            Default::default()
        }
    }

    ///`FirewallFilterRulesSingleResponseDeleteResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/firewall_schemas-action"
    ///    },
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/
    /// firewall_firewall-rules_components-schemas-description"
    ///    },
    ///    "filter": {
    ///      "oneOf": [
    ///        {
    ///          "$ref": "#/components/schemas/firewall_filter"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/firewall_deleted-filter"
    ///        }
    ///      ]
    ///    },
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_firewall-rules_components-schemas-id"
    ///    },
    ///    "paused": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-paused"
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-priority"
    ///    },
    ///    "products": {
    ///      "$ref": "#/components/schemas/firewall_products"
    ///    },
    ///    "ref": {
    ///      "$ref": "#/components/schemas/firewall_ref"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterRulesSingleResponseDeleteResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub action: ::std::option::Option<FirewallSchemasAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<FirewallFirewallRulesComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filter: ::std::option::Option<FirewallFilterRulesSingleResponseDeleteResultFilter>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallFirewallRulesComponentsSchemasId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub paused: ::std::option::Option<FirewallComponentsSchemasPaused>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<FirewallComponentsSchemasPriority>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub products: ::std::option::Option<FirewallProducts>,
        #[serde(
            rename = "ref",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub ref_: ::std::option::Option<FirewallRef>,
    }

    impl ::std::default::Default for FirewallFilterRulesSingleResponseDeleteResult {
        fn default() -> Self {
            Self {
                action: Default::default(),
                description: Default::default(),
                filter: Default::default(),
                id: Default::default(),
                paused: Default::default(),
                priority: Default::default(),
                products: Default::default(),
                ref_: Default::default(),
            }
        }
    }

    impl FirewallFilterRulesSingleResponseDeleteResult {
        pub fn builder() -> crate::firewall::builder::FirewallFilterRulesSingleResponseDeleteResult {
            Default::default()
        }
    }

    ///`FirewallFilterRulesSingleResponseDeleteResultFilter`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_filter"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_deleted-filter"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum FirewallFilterRulesSingleResponseDeleteResultFilter {
        Filter(FirewallFilter),
        DeletedFilter(FirewallDeletedFilter),
    }

    impl ::std::convert::From<FirewallFilter> for FirewallFilterRulesSingleResponseDeleteResultFilter {
        fn from(value: FirewallFilter) -> Self {
            Self::Filter(value)
        }
    }

    impl ::std::convert::From<FirewallDeletedFilter>
        for FirewallFilterRulesSingleResponseDeleteResultFilter
    {
        fn from(value: FirewallDeletedFilter) -> Self {
            Self::DeletedFilter(value)
        }
    }

    ///`FirewallFilterRulesSingleResponseResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/firewall_schemas-action"
    ///    },
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/
    /// firewall_firewall-rules_components-schemas-description"
    ///    },
    ///    "filter": {
    ///      "oneOf": [
    ///        {
    ///          "$ref": "#/components/schemas/firewall_filter"
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/firewall_deleted-filter"
    ///        }
    ///      ]
    ///    },
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_firewall-rules_components-schemas-id"
    ///    },
    ///    "paused": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-paused"
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-priority"
    ///    },
    ///    "products": {
    ///      "$ref": "#/components/schemas/firewall_products"
    ///    },
    ///    "ref": {
    ///      "$ref": "#/components/schemas/firewall_ref"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilterRulesSingleResponseResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub action: ::std::option::Option<FirewallSchemasAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<FirewallFirewallRulesComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub filter: ::std::option::Option<FirewallFilterRulesSingleResponseResultFilter>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallFirewallRulesComponentsSchemasId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub paused: ::std::option::Option<FirewallComponentsSchemasPaused>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<FirewallComponentsSchemasPriority>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub products: ::std::option::Option<FirewallProducts>,
        #[serde(
            rename = "ref",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub ref_: ::std::option::Option<FirewallRef>,
    }

    impl ::std::default::Default for FirewallFilterRulesSingleResponseResult {
        fn default() -> Self {
            Self {
                action: Default::default(),
                description: Default::default(),
                filter: Default::default(),
                id: Default::default(),
                paused: Default::default(),
                priority: Default::default(),
                products: Default::default(),
                ref_: Default::default(),
            }
        }
    }

    impl FirewallFilterRulesSingleResponseResult {
        pub fn builder() -> crate::firewall::builder::FirewallFilterRulesSingleResponseResult {
            Default::default()
        }
    }

    ///`FirewallFilterRulesSingleResponseResultFilter`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_filter"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_deleted-filter"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum FirewallFilterRulesSingleResponseResultFilter {
        Filter(FirewallFilter),
        DeletedFilter(FirewallDeletedFilter),
    }

    impl ::std::convert::From<FirewallFilter> for FirewallFilterRulesSingleResponseResultFilter {
        fn from(value: FirewallFilter) -> Self {
            Self::Filter(value)
        }
    }

    impl ::std::convert::From<FirewallDeletedFilter> for FirewallFilterRulesSingleResponseResultFilter {
        fn from(value: FirewallDeletedFilter) -> Self {
            Self::DeletedFilter(value)
        }
    }

    ///`FirewallFilters`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "configuration.target": {
    ///      "description": "The target to search in existing rules.",
    ///      "examples": [
    ///        "ip"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "ip",
    ///        "ip_range",
    ///        "asn",
    ///        "country"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "configuration.value": {
    ///      "description": "The target value to search for in existing rules:
    /// an IP address, an IP address range, or a country code, depending on the
    /// provided `configuration.target`.\nNotes: You can search for a single
    /// IPv4 address, an IP address range with a subnet of '/16' or '/24', or a
    /// two-letter ISO-3166-1 alpha-2 country code.",
    ///      "examples": [
    ///        "198.51.100.4"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "match": {
    ///      "description": "When set to `all`, all the search requirements must
    /// match. When set to `any`, only one of the search requirements has to
    /// match.",
    ///      "type": "string",
    ///      "enum": [
    ///        "any",
    ///        "all"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_schemas-mode"
    ///    },
    ///    "notes": {
    ///      "description": "The string to search for in the notes of existing
    /// IP Access rules.\nNotes: For example, the string 'attack' would match IP
    /// Access rules with notes 'Attack 26/02' and 'Attack 27/02'. The search is
    /// case insensitive.",
    ///      "examples": [
    ///        "my note"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFilters {
        ///The target to search in existing rules.
        #[serde(
            rename = "configuration.target",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub configuration_target: ::std::option::Option<FirewallFiltersConfigurationTarget>,
        ///The target value to search for in existing rules: an IP address, an
        /// IP address range, or a country code, depending on the provided
        /// `configuration.target`. Notes: You can search for a single
        /// IPv4 address, an IP address range with a subnet of '/16' or '/24',
        /// or a two-letter ISO-3166-1 alpha-2 country code.
        #[serde(
            rename = "configuration.value",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub configuration_value: ::std::option::Option<::std::string::String>,
        ///When set to `all`, all the search requirements must match. When set
        /// to `any`, only one of the search requirements has to match.
        #[serde(
            rename = "match",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub match_: ::std::option::Option<FirewallFiltersMatch>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mode: ::std::option::Option<FirewallSchemasMode>,
        ///The string to search for in the notes of existing IP Access rules.
        ///Notes: For example, the string 'attack' would match IP Access rules
        /// with notes 'Attack 26/02' and 'Attack 27/02'. The search is case
        /// insensitive.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallFilters {
        fn default() -> Self {
            Self {
                configuration_target: Default::default(),
                configuration_value: Default::default(),
                match_: Default::default(),
                mode: Default::default(),
                notes: Default::default(),
            }
        }
    }

    impl FirewallFilters {
        pub fn builder() -> crate::firewall::builder::FirewallFilters {
            Default::default()
        }
    }

    ///An informative summary of the filter.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An informative summary of the filter.",
    ///  "examples": [
    ///    "Restrict access from these browsers on this address range."
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 500
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallFiltersComponentsSchemasDescription(::std::string::String);

    impl ::std::ops::Deref for FirewallFiltersComponentsSchemasDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallFiltersComponentsSchemasDescription> for ::std::string::String {
        fn from(value: FirewallFiltersComponentsSchemasDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallFiltersComponentsSchemasDescription {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 500usize {
                return Err("longer than 500 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallFiltersComponentsSchemasDescription {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallFiltersComponentsSchemasDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The unique identifier of the filter.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier of the filter.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "372e67954025e0ba6aaa6d586b9e0b61"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallFiltersComponentsSchemasId(::std::string::String);

    impl ::std::ops::Deref for FirewallFiltersComponentsSchemasId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallFiltersComponentsSchemasId> for ::std::string::String {
        fn from(value: FirewallFiltersComponentsSchemasId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallFiltersComponentsSchemasId {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallFiltersComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallFiltersComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallFiltersComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallFiltersComponentsSchemasId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///When true, indicates that the filter is currently paused.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When true, indicates that the filter is currently
    /// paused.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallFiltersComponentsSchemasPaused(pub bool);

    impl ::std::ops::Deref for FirewallFiltersComponentsSchemasPaused {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallFiltersComponentsSchemasPaused> for bool {
        fn from(value: FirewallFiltersComponentsSchemasPaused) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for FirewallFiltersComponentsSchemasPaused {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallFiltersComponentsSchemasPaused {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallFiltersComponentsSchemasPaused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallFiltersComponentsSchemasPaused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallFiltersComponentsSchemasPaused {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///An informative summary of the firewall rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An informative summary of the firewall rule.",
    ///  "examples": [
    ///    "Blocks traffic identified during investigation for MIR-31"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 500
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallFirewallRulesComponentsSchemasDescription(::std::string::String);

    impl ::std::ops::Deref for FirewallFirewallRulesComponentsSchemasDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallFirewallRulesComponentsSchemasDescription>
        for ::std::string::String
    {
        fn from(value: FirewallFirewallRulesComponentsSchemasDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallFirewallRulesComponentsSchemasDescription {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 500usize {
                return Err("longer than 500 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallFirewallRulesComponentsSchemasDescription {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallFirewallRulesComponentsSchemasDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The unique identifier of the firewall rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier of the firewall rule.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "372e67954025e0ba6aaa6d586b9e0b60"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallFirewallRulesComponentsSchemasId(::std::string::String);

    impl ::std::ops::Deref for FirewallFirewallRulesComponentsSchemasId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallFirewallRulesComponentsSchemasId> for ::std::string::String {
        fn from(value: FirewallFirewallRulesComponentsSchemasId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallFirewallRulesComponentsSchemasId {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallFirewallRulesComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallFirewallRulesComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallFirewallRulesComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallFirewallRulesComponentsSchemasId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallFirewalluablock`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "configuration": {
    ///      "$ref": "#/components/schemas/firewall_schemas-configuration"
    ///    },
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/
    /// firewall_firewalluablock_components-schemas-description"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_components-ua-rule-id"
    ///    },
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_components-schemas-mode"
    ///    },
    ///    "paused": {
    ///      "$ref": "#/components/schemas/firewall_schemas-paused"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFirewalluablock {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub configuration: ::std::option::Option<FirewallSchemasConfiguration>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<FirewallFirewalluablockComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallComponentsUaRuleId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mode: ::std::option::Option<FirewallComponentsSchemasMode>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub paused: ::std::option::Option<FirewallSchemasPaused>,
    }

    impl ::std::default::Default for FirewallFirewalluablock {
        fn default() -> Self {
            Self {
                configuration: Default::default(),
                description: Default::default(),
                id: Default::default(),
                mode: Default::default(),
                paused: Default::default(),
            }
        }
    }

    impl FirewallFirewalluablock {
        pub fn builder() -> crate::firewall::builder::FirewallFirewalluablock {
            Default::default()
        }
    }

    ///An informative summary of the rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An informative summary of the rule.",
    ///  "examples": [
    ///    "Prevent access from abusive clients identified by this User Agent to
    /// mitigate a DDoS attack"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 1024
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallFirewalluablockComponentsSchemasDescription(::std::string::String);

    impl ::std::ops::Deref for FirewallFirewalluablockComponentsSchemasDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallFirewalluablockComponentsSchemasDescription>
        for ::std::string::String
    {
        fn from(value: FirewallFirewalluablockComponentsSchemasDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallFirewalluablockComponentsSchemasDescription {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallFirewalluablockComponentsSchemasDescription {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallFirewalluablockComponentsSchemasDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallFirewalluablockResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/firewall_firewalluablock"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFirewalluablockResponseCollection {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<FirewallFirewalluablock>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallFirewalluablockResponseCollection {
        pub fn builder() -> crate::firewall::builder::FirewallFirewalluablockResponseCollection {
            Default::default()
        }
    }

    ///`FirewallFirewalluablockResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/firewall_firewalluablock"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallFirewalluablockResponseSingle {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallFirewalluablock,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallFirewalluablockResponseSingle {
        pub fn builder() -> crate::firewall::builder::FirewallFirewalluablockResponseSingle {
            Default::default()
        }
    }

    ///An object that allows you to enable or disable WAF rule groups for the
    /// current WAF override. Each key of this object must be the ID of a WAF
    /// rule group, and each value must be a valid WAF action (usually `default`
    /// or `disable`). When creating a new URI-based WAF override, you must
    /// provide a `groups` object or a `rules` object.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An object that allows you to enable or disable WAF rule
    /// groups for the current WAF override. Each key of this object must be the
    /// ID of a WAF rule group, and each value must be a valid WAF action
    /// (usually `default` or `disable`). When creating a new URI-based WAF
    /// override, you must provide a `groups` object or a `rules` object.",
    ///  "examples": [
    ///    {
    ///      "ea8687e59929c1fd05ba97574ad43f77": "default"
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallGroups(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);

    impl ::std::ops::Deref for FirewallGroups {
        type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
        fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallGroups>
        for ::serde_json::Map<::std::string::String, ::serde_json::Value>
    {
        fn from(value: FirewallGroups) -> Self {
            value.0
        }
    }

    ///The unique identifier of the rate limit.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier of the rate limit.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "372e67954025e0ba6aaa6d586b9e0b59"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallId(::std::string::String);

    impl ::std::ops::Deref for FirewallId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallId> for ::std::string::String {
        fn from(value: FirewallId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallId {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Defines an identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines an identifier.",
    ///  "readOnly": true,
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
    pub struct FirewallIdentifier(::std::string::String);

    impl ::std::ops::Deref for FirewallIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallIdentifier> for ::std::string::String {
        fn from(value: FirewallIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallIdentifier {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallIpConfiguration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "An IP address configuration.",
    ///  "type": "object",
    ///  "properties": {
    ///    "target": {
    ///      "description": "The configuration target. You must set the target
    /// to `ip` when specifying an IP address in the rule.",
    ///      "examples": [
    ///        "ip"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "ip"
    ///      ]
    ///    },
    ///    "value": {
    ///      "description": "The IP address to match. This address will be
    /// compared to the IP address of incoming requests.",
    ///      "examples": [
    ///        "198.51.100.4"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallIpConfiguration {
        ///The configuration target. You must set the target to `ip` when
        /// specifying an IP address in the rule.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<FirewallIpConfigurationTarget>,
        ///The IP address to match. This address will be compared to the IP
        /// address of incoming requests.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallIpConfiguration {
        fn default() -> Self {
            Self {
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallIpConfiguration {
        pub fn builder() -> crate::firewall::builder::FirewallIpConfiguration {
            Default::default()
        }
    }

    ///`FirewallIpv6Configuration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "An IPv6 address configuration.",
    ///  "type": "object",
    ///  "properties": {
    ///    "target": {
    ///      "description": "The configuration target. You must set the target
    /// to `ip6` when specifying an IPv6 address in the rule.",
    ///      "examples": [
    ///        "ip6"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "ip6"
    ///      ]
    ///    },
    ///    "value": {
    ///      "description": "The IPv6 address to match.",
    ///      "examples": [
    ///        "2001:DB8:100::CF"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallIpv6Configuration {
        ///The configuration target. You must set the target to `ip6` when
        /// specifying an IPv6 address in the rule.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<FirewallIpv6ConfigurationTarget>,
        ///The IPv6 address to match.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallIpv6Configuration {
        fn default() -> Self {
            Self {
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallIpv6Configuration {
        pub fn builder() -> crate::firewall::builder::FirewallIpv6Configuration {
            Default::default()
        }
    }

    ///An informative summary of the rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An informative summary of the rule.",
    ///  "examples": [
    ///    "Restrict access to these endpoints to requests from a known IP
    /// address"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 1024
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallLockdownsComponentsSchemasDescription(::std::string::String);

    impl ::std::ops::Deref for FirewallLockdownsComponentsSchemasDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallLockdownsComponentsSchemasDescription> for ::std::string::String {
        fn from(value: FirewallLockdownsComponentsSchemasDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallLockdownsComponentsSchemasDescription {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallLockdownsComponentsSchemasDescription {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallLockdownsComponentsSchemasDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The unique identifier of the Zone Lockdown rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier of the Zone Lockdown rule.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "372e67954025e0ba6aaa6d586b9e0b59"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallLockdownsComponentsSchemasId(::std::string::String);

    impl ::std::ops::Deref for FirewallLockdownsComponentsSchemasId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallLockdownsComponentsSchemasId> for ::std::string::String {
        fn from(value: FirewallLockdownsComponentsSchemasId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallLockdownsComponentsSchemasId {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallLockdownsComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallLockdownsComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallLockdownsComponentsSchemasId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallLockdownsComponentsSchemasId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallMatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "headers": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "properties": {
    ///          "name": {
    ///            "$ref": "#/components/schemas/firewall_header_name"
    ///          },
    ///          "op": {
    ///            "$ref": "#/components/schemas/firewall_header_op"
    ///          },
    ///          "value": {
    ///            "$ref": "#/components/schemas/firewall_header_value"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "request": {
    ///      "type": "object",
    ///      "properties": {
    ///        "methods": {
    ///          "$ref": "#/components/schemas/firewall_methods"
    ///        },
    ///        "schemes": {
    ///          "$ref": "#/components/schemas/firewall_schemes"
    ///        },
    ///        "url": {
    ///          "$ref": "#/components/schemas/firewall_url"
    ///        }
    ///      }
    ///    },
    ///    "response": {
    ///      "type": "object",
    ///      "properties": {
    ///        "origin_traffic": {
    ///          "$ref": "#/components/schemas/firewall_origin_traffic"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallMatch {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub headers: ::std::vec::Vec<FirewallMatchHeadersItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub request: ::std::option::Option<FirewallMatchRequest>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub response: ::std::option::Option<FirewallMatchResponse>,
    }

    impl ::std::default::Default for FirewallMatch {
        fn default() -> Self {
            Self {
                headers: Default::default(),
                request: Default::default(),
                response: Default::default(),
            }
        }
    }

    impl FirewallMatch {
        pub fn builder() -> crate::firewall::builder::FirewallMatch {
            Default::default()
        }
    }

    ///`FirewallMatchHeadersItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "name": {
    ///      "$ref": "#/components/schemas/firewall_header_name"
    ///    },
    ///    "op": {
    ///      "$ref": "#/components/schemas/firewall_header_op"
    ///    },
    ///    "value": {
    ///      "$ref": "#/components/schemas/firewall_header_value"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallMatchHeadersItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<FirewallHeaderName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub op: ::std::option::Option<FirewallHeaderOp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<FirewallHeaderValue>,
    }

    impl ::std::default::Default for FirewallMatchHeadersItem {
        fn default() -> Self {
            Self {
                name: Default::default(),
                op: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallMatchHeadersItem {
        pub fn builder() -> crate::firewall::builder::FirewallMatchHeadersItem {
            Default::default()
        }
    }

    ///`FirewallMatchRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "methods": {
    ///      "$ref": "#/components/schemas/firewall_methods"
    ///    },
    ///    "schemes": {
    ///      "$ref": "#/components/schemas/firewall_schemes"
    ///    },
    ///    "url": {
    ///      "$ref": "#/components/schemas/firewall_url"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallMatchRequest {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub methods: ::std::option::Option<FirewallMethods>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub schemes: ::std::option::Option<FirewallSchemes>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub url: ::std::option::Option<FirewallUrl>,
    }

    impl ::std::default::Default for FirewallMatchRequest {
        fn default() -> Self {
            Self {
                methods: Default::default(),
                schemes: Default::default(),
                url: Default::default(),
            }
        }
    }

    impl FirewallMatchRequest {
        pub fn builder() -> crate::firewall::builder::FirewallMatchRequest {
            Default::default()
        }
    }

    ///`FirewallMatchResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "origin_traffic": {
    ///      "$ref": "#/components/schemas/firewall_origin_traffic"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallMatchResponse {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub origin_traffic: ::std::option::Option<FirewallOriginTraffic>,
    }

    impl ::std::default::Default for FirewallMatchResponse {
        fn default() -> Self {
            Self {
                origin_traffic: Default::default(),
            }
        }
    }

    impl FirewallMatchResponse {
        pub fn builder() -> crate::firewall::builder::FirewallMatchResponse {
            Default::default()
        }
    }

    ///`FirewallMessages`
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
    pub struct FirewallMessages(pub ::std::vec::Vec<FirewallMessagesItem>);

    impl ::std::ops::Deref for FirewallMessages {
        type Target = ::std::vec::Vec<FirewallMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<FirewallMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallMessages> for ::std::vec::Vec<FirewallMessagesItem> {
        fn from(value: FirewallMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<FirewallMessagesItem>> for FirewallMessages {
        fn from(value: ::std::vec::Vec<FirewallMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`FirewallMessagesItem`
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
    pub struct FirewallMessagesItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl FirewallMessagesItem {
        pub fn builder() -> crate::firewall::builder::FirewallMessagesItem {
            Default::default()
        }
    }

    ///The HTTP methods to match. You can specify a subset (for example,
    /// `['POST','PUT']`) or all methods (`['_ALL_']`). This field is optional
    /// when creating a rate limit.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The HTTP methods to match. You can specify a subset
    /// (for example, `['POST','PUT']`) or all methods (`['_ALL_']`). This field
    /// is optional when creating a rate limit.",
    ///  "examples": [
    ///    [
    ///      "GET",
    ///      "POST"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "description": "An HTTP method or `_ALL_` to indicate all methods.",
    ///    "examples": [
    ///      "GET"
    ///    ],
    ///    "type": "string",
    ///    "enum": [
    ///      "GET",
    ///      "POST",
    ///      "PUT",
    ///      "DELETE",
    ///      "PATCH",
    ///      "HEAD",
    ///      "_ALL_"
    ///    ],
    ///    "x-auditable": true
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallMethods(pub ::std::vec::Vec<FirewallMethodsItem>);

    impl ::std::ops::Deref for FirewallMethods {
        type Target = ::std::vec::Vec<FirewallMethodsItem>;
        fn deref(&self) -> &::std::vec::Vec<FirewallMethodsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallMethods> for ::std::vec::Vec<FirewallMethodsItem> {
        fn from(value: FirewallMethods) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<FirewallMethodsItem>> for FirewallMethods {
        fn from(value: ::std::vec::Vec<FirewallMethodsItem>) -> Self {
            Self(value)
        }
    }

    ///The timestamp of when the rule was last modified.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The timestamp of when the rule was last modified.",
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
    pub struct FirewallModifiedOn(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for FirewallModifiedOn {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallModifiedOn> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: FirewallModifiedOn) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for FirewallModifiedOn {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallModifiedOn {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallModifiedOn {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallModifiedOn {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallModifiedOn {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///When true, only the uncached traffic served from your origin servers
    /// will count towards rate limiting. In this case, any cached traffic
    /// served by Cloudflare will not count towards rate limiting. This field is
    /// optional. Notes: This field is deprecated. Instead, use response
    /// headers and set "origin_traffic" to "false" to avoid legacy behaviour
    /// interacting with the "response_headers" property.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When true, only the uncached traffic served from your
    /// origin servers will count towards rate limiting. In this case, any
    /// cached traffic served by Cloudflare will not count towards rate
    /// limiting. This field is optional.\nNotes: This field is deprecated.
    /// Instead, use response headers and set \"origin_traffic\" to \"false\" to
    /// avoid legacy behaviour interacting with the \"response_headers\"
    /// property.",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallOriginTraffic(pub bool);

    impl ::std::ops::Deref for FirewallOriginTraffic {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallOriginTraffic> for bool {
        fn from(value: FirewallOriginTraffic) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for FirewallOriginTraffic {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallOriginTraffic {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallOriginTraffic {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallOriginTraffic {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallOriginTraffic {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallOverride`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/firewall_components-schemas-description"
    ///    },
    ///    "groups": {
    ///      "$ref": "#/components/schemas/firewall_groups"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_overrides-id"
    ///    },
    ///    "paused": {
    ///      "$ref": "#/components/schemas/firewall_paused"
    ///    },
    ///    "priority": {
    ///      "$ref": "#/components/schemas/firewall_priority"
    ///    },
    ///    "rewrite_action": {
    ///      "$ref": "#/components/schemas/firewall_rewrite_action"
    ///    },
    ///    "rules": {
    ///      "$ref": "#/components/schemas/firewall_rules"
    ///    },
    ///    "urls": {
    ///      "$ref": "#/components/schemas/firewall_urls"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallOverride {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<FirewallComponentsSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub groups: ::std::option::Option<FirewallGroups>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallOverridesId>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub paused: ::std::option::Option<FirewallPaused>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub priority: ::std::option::Option<FirewallPriority>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rewrite_action: ::std::option::Option<FirewallRewriteAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rules: ::std::option::Option<FirewallRules>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub urls: ::std::option::Option<FirewallUrls>,
    }

    impl ::std::default::Default for FirewallOverride {
        fn default() -> Self {
            Self {
                description: Default::default(),
                groups: Default::default(),
                id: Default::default(),
                paused: Default::default(),
                priority: Default::default(),
                rewrite_action: Default::default(),
                rules: Default::default(),
                urls: Default::default(),
            }
        }
    }

    impl FirewallOverride {
        pub fn builder() -> crate::firewall::builder::FirewallOverride {
            Default::default()
        }
    }

    ///`FirewallOverrideResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/firewall_override"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallOverrideResponseCollection {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<FirewallOverride>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallOverrideResponseCollection {
        pub fn builder() -> crate::firewall::builder::FirewallOverrideResponseCollection {
            Default::default()
        }
    }

    ///`FirewallOverrideResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/firewall_override"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallOverrideResponseSingle {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallOverride,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallOverrideResponseSingle {
        pub fn builder() -> crate::firewall::builder::FirewallOverrideResponseSingle {
            Default::default()
        }
    }

    ///The unique identifier of the WAF override.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier of the WAF override.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "de677e5818985db1285d0e80225f06e5"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallOverridesId(::std::string::String);

    impl ::std::ops::Deref for FirewallOverridesId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallOverridesId> for ::std::string::String {
        fn from(value: FirewallOverridesId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallOverridesId {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallOverridesId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallOverridesId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallOverridesId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallOverridesId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallPackage`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_package_definition"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/firewall_anomaly_package"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum FirewallPackage {
        PackageDefinition(FirewallPackageDefinition),
        AnomalyPackage(FirewallAnomalyPackage),
    }

    impl ::std::convert::From<FirewallPackageDefinition> for FirewallPackage {
        fn from(value: FirewallPackageDefinition) -> Self {
            Self::PackageDefinition(value)
        }
    }

    impl ::std::convert::From<FirewallAnomalyPackage> for FirewallPackage {
        fn from(value: FirewallAnomalyPackage) -> Self {
            Self::AnomalyPackage(value)
        }
    }

    ///`FirewallPackageDefinition`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "Traditional WAF package",
    ///  "type": "object",
    ///  "required": [
    ///    "description",
    ///    "detection_mode",
    ///    "id",
    ///    "name",
    ///    "zone_id"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "$ref": "#/components/schemas/firewall_schemas-description"
    ///    },
    ///    "detection_mode": {
    ///      "$ref": "#/components/schemas/firewall_detection_mode"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_identifier"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/firewall_name"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/firewall_status"
    ///    },
    ///    "zone_id": {
    ///      "$ref": "#/components/schemas/firewall_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallPackageDefinition {
        pub description: FirewallSchemasDescription,
        pub detection_mode: FirewallDetectionMode,
        pub id: FirewallIdentifier,
        pub name: FirewallName,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<FirewallStatus>,
        pub zone_id: FirewallIdentifier,
    }

    impl FirewallPackageDefinition {
        pub fn builder() -> crate::firewall::builder::FirewallPackageDefinition {
            Default::default()
        }
    }

    ///Defines a package identifier.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines a package identifier.",
    ///  "readOnly": true,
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
    pub struct FirewallPackageId(::std::string::String);

    impl ::std::ops::Deref for FirewallPackageId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallPackageId> for ::std::string::String {
        fn from(value: FirewallPackageId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallPackageId {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallPackageId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallPackageId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallPackageId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallPackageId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallPackageResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/firewall_package"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallPackageResponseCollection {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<FirewallApiResponseCollection>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<FirewallPackageResponseCollectionSubtype1>,
    }

    impl ::std::default::Default for FirewallPackageResponseCollection {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl FirewallPackageResponseCollection {
        pub fn builder() -> crate::firewall::builder::FirewallPackageResponseCollection {
            Default::default()
        }
    }

    ///`FirewallPackageResponseCollectionSubtype1`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "result": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/firewall_package"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallPackageResponseCollectionSubtype1 {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<FirewallPackage>,
    }

    impl ::std::default::Default for FirewallPackageResponseCollectionSubtype1 {
        fn default() -> Self {
            Self {
                result: Default::default(),
            }
        }
    }

    impl FirewallPackageResponseCollectionSubtype1 {
        pub fn builder() -> crate::firewall::builder::FirewallPackageResponseCollectionSubtype1 {
            Default::default()
        }
    }

    ///`FirewallPackageResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum FirewallPackageResponseSingle {
        FirewallApiResponseSingle(FirewallApiResponseSingle),
        Object {
            #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
            result: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        },
    }

    impl ::std::convert::From<FirewallApiResponseSingle> for FirewallPackageResponseSingle {
        fn from(value: FirewallApiResponseSingle) -> Self {
            Self::FirewallApiResponseSingle(value)
        }
    }

    ///When true, indicates that the rule is currently paused.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When true, indicates that the rule is currently
    /// paused.",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallPaused(pub bool);

    impl ::std::ops::Deref for FirewallPaused {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallPaused> for bool {
        fn from(value: FirewallPaused) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for FirewallPaused {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallPaused {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallPaused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallPaused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallPaused {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallPeriod`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The time in seconds (an integer value) to count
    /// matching traffic. If the count exceeds the configured threshold within
    /// this period, Cloudflare will perform the configured action.",
    ///  "examples": [
    ///    900
    ///  ],
    ///  "type": "number",
    ///  "maximum": 86400.0,
    ///  "minimum": 10.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallPeriod(pub f64);

    impl ::std::ops::Deref for FirewallPeriod {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallPeriod> for f64 {
        fn from(value: FirewallPeriod) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for FirewallPeriod {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallPeriod {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallPeriod {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallPeriod {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallPeriod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallPriority`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The relative priority of the current URI-based WAF
    /// override when multiple overrides match a single URL. A lower number
    /// indicates higher priority. Higher priority overrides may overwrite
    /// values set by lower priority overrides.",
    ///  "examples": [
    ///    1
    ///  ],
    ///  "type": "number",
    ///  "maximum": 1000000000.0,
    ///  "minimum": -1000000000.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallPriority(pub f64);

    impl ::std::ops::Deref for FirewallPriority {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallPriority> for f64 {
        fn from(value: FirewallPriority) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for FirewallPriority {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallPriority {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallPriority {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallPriority {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallPriority {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallProducts`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "description": "A list of products to bypass for a request when using
    /// the `bypass` action.",
    ///    "examples": [
    ///      "waf"
    ///    ],
    ///    "type": "string",
    ///    "enum": [
    ///      "zoneLockdown",
    ///      "uaBlock",
    ///      "bic",
    ///      "hot",
    ///      "securityLevel",
    ///      "rateLimit",
    ///      "waf"
    ///    ]
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallProducts(pub ::std::vec::Vec<FirewallProductsItem>);

    impl ::std::ops::Deref for FirewallProducts {
        type Target = ::std::vec::Vec<FirewallProductsItem>;
        fn deref(&self) -> &::std::vec::Vec<FirewallProductsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallProducts> for ::std::vec::Vec<FirewallProductsItem> {
        fn from(value: FirewallProducts) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<FirewallProductsItem>> for FirewallProducts {
        fn from(value: ::std::vec::Vec<FirewallProductsItem>) -> Self {
            Self(value)
        }
    }

    ///Defines the unique identifier of the rate limit.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the unique identifier of the rate limit.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "372e67954025e0ba6aaa6d586b9e0b59"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallRateLimitId(::std::string::String);

    impl ::std::ops::Deref for FirewallRateLimitId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallRateLimitId> for ::std::string::String {
        fn from(value: FirewallRateLimitId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallRateLimitId {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallRateLimitId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallRateLimitId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallRateLimitId {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallRateLimitId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallRateLimits`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_ratelimit"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallRateLimits(pub FirewallRatelimit);

    impl ::std::ops::Deref for FirewallRateLimits {
        type Target = FirewallRatelimit;
        fn deref(&self) -> &FirewallRatelimit {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallRateLimits> for FirewallRatelimit {
        fn from(value: FirewallRateLimits) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<FirewallRatelimit> for FirewallRateLimits {
        fn from(value: FirewallRatelimit) -> Self {
            Self(value)
        }
    }

    ///`FirewallRatelimit`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/firewall_action"
    ///    },
    ///    "bypass": {
    ///      "$ref": "#/components/schemas/firewall_bypass"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/firewall_description"
    ///    },
    ///    "disabled": {
    ///      "$ref": "#/components/schemas/firewall_disabled"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_id"
    ///    },
    ///    "match": {
    ///      "$ref": "#/components/schemas/firewall_match"
    ///    },
    ///    "period": {
    ///      "$ref": "#/components/schemas/firewall_period"
    ///    },
    ///    "threshold": {
    ///      "$ref": "#/components/schemas/firewall_threshold"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRatelimit {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub action: ::std::option::Option<FirewallAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub bypass: ::std::option::Option<FirewallBypass>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<FirewallDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disabled: ::std::option::Option<FirewallDisabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallId>,
        #[serde(
            rename = "match",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub match_: ::std::option::Option<FirewallMatch>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub period: ::std::option::Option<FirewallPeriod>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub threshold: ::std::option::Option<FirewallThreshold>,
    }

    impl ::std::default::Default for FirewallRatelimit {
        fn default() -> Self {
            Self {
                action: Default::default(),
                bypass: Default::default(),
                description: Default::default(),
                disabled: Default::default(),
                id: Default::default(),
                match_: Default::default(),
                period: Default::default(),
                threshold: Default::default(),
            }
        }
    }

    impl FirewallRatelimit {
        pub fn builder() -> crate::firewall::builder::FirewallRatelimit {
            Default::default()
        }
    }

    ///`FirewallRatelimitResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/firewall_rate-limits"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRatelimitResponseCollection {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<FirewallRatelimit>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallRatelimitResponseCollection {
        pub fn builder() -> crate::firewall::builder::FirewallRatelimitResponseCollection {
            Default::default()
        }
    }

    ///`FirewallRatelimitResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/firewall_rate-limits"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRatelimitResponseSingle {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallRatelimit,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallRatelimitResponseSingle {
        pub fn builder() -> crate::firewall::builder::FirewallRatelimitResponseSingle {
            Default::default()
        }
    }

    ///A short reference tag. Allows you to select related firewall rules.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A short reference tag. Allows you to select related
    /// firewall rules.",
    ///  "examples": [
    ///    "MIR-31"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 50
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallRef(::std::string::String);

    impl ::std::ops::Deref for FirewallRef {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallRef> for ::std::string::String {
        fn from(value: FirewallRef) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallRef {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 50usize {
                return Err("longer than 50 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallRef {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallRef {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallRef {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallRef {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/firewall_schemas-rule"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallResponseCollection {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<FirewallResponseCollectionResultItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallResponseCollection {
        pub fn builder() -> crate::firewall::builder::FirewallResponseCollection {
            Default::default()
        }
    }

    ///`FirewallResponseCollectionResultItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "allowed_modes",
    ///    "configuration",
    ///    "id",
    ///    "mode",
    ///    "scope"
    ///  ],
    ///  "properties": {
    ///    "allowed_modes": {
    ///      "description": "The available actions that a rule can apply to a
    /// matched request.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        [
    ///          "whitelist",
    ///          "block",
    ///          "challenge",
    ///          "js_challenge",
    ///          "managed_challenge"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/firewall_schemas-mode"
    ///      }
    ///    },
    ///    "configuration": {
    ///      "$ref": "#/components/schemas/firewall_configuration"
    ///    },
    ///    "created_on": {
    ///      "description": "The timestamp of when the rule was created.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_schemas-identifier"
    ///    },
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_schemas-mode"
    ///    },
    ///    "modified_on": {
    ///      "description": "The timestamp of when the rule was last modified.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "notes": {
    ///      "$ref": "#/components/schemas/firewall_notes"
    ///    },
    ///    "scope": {
    ///      "description": "All zones owned by the user will have the rule
    /// applied.",
    ///      "readOnly": true,
    ///      "type": "object",
    ///      "properties": {
    ///        "email": {
    ///          "$ref": "#/components/schemas/firewall_email"
    ///        },
    ///        "id": {
    ///          "$ref": "#/components/schemas/firewall_identifier"
    ///        },
    ///        "type": {
    ///          "description": "Defines the scope of the rule.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            "user"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "user",
    ///            "organization"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallResponseCollectionResultItem {
        ///The available actions that a rule can apply to a matched request.
        pub allowed_modes: ::std::vec::Vec<FirewallSchemasMode>,
        pub configuration: FirewallConfiguration,
        ///The timestamp of when the rule was created.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub id: FirewallSchemasIdentifier,
        pub mode: FirewallSchemasMode,
        ///The timestamp of when the rule was last modified.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<FirewallNotes>,
        pub scope: FirewallResponseCollectionResultItemScope,
    }

    impl FirewallResponseCollectionResultItem {
        pub fn builder() -> crate::firewall::builder::FirewallResponseCollectionResultItem {
            Default::default()
        }
    }

    ///All zones owned by the user will have the rule applied.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "All zones owned by the user will have the rule
    /// applied.",
    ///  "readOnly": true,
    ///  "type": "object",
    ///  "properties": {
    ///    "email": {
    ///      "$ref": "#/components/schemas/firewall_email"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_identifier"
    ///    },
    ///    "type": {
    ///      "description": "Defines the scope of the rule.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "user"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "user",
    ///        "organization"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallResponseCollectionResultItemScope {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub email: ::std::option::Option<FirewallEmail>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallIdentifier>,
        ///Defines the scope of the rule.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<FirewallResponseCollectionResultItemScopeType>,
    }

    impl ::std::default::Default for FirewallResponseCollectionResultItemScope {
        fn default() -> Self {
            Self {
                email: Default::default(),
                id: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl FirewallResponseCollectionResultItemScope {
        pub fn builder() -> crate::firewall::builder::FirewallResponseCollectionResultItemScope {
            Default::default()
        }
    }

    ///`FirewallResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/firewall_schemas-rule"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallResponseSingle {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallResponseSingleResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallResponseSingle {
        pub fn builder() -> crate::firewall::builder::FirewallResponseSingle {
            Default::default()
        }
    }

    ///`FirewallResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "allowed_modes",
    ///    "configuration",
    ///    "id",
    ///    "mode",
    ///    "scope"
    ///  ],
    ///  "properties": {
    ///    "allowed_modes": {
    ///      "description": "The available actions that a rule can apply to a
    /// matched request.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        [
    ///          "whitelist",
    ///          "block",
    ///          "challenge",
    ///          "js_challenge",
    ///          "managed_challenge"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/firewall_schemas-mode"
    ///      }
    ///    },
    ///    "configuration": {
    ///      "$ref": "#/components/schemas/firewall_configuration"
    ///    },
    ///    "created_on": {
    ///      "description": "The timestamp of when the rule was created.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_schemas-identifier"
    ///    },
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_schemas-mode"
    ///    },
    ///    "modified_on": {
    ///      "description": "The timestamp of when the rule was last modified.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "notes": {
    ///      "$ref": "#/components/schemas/firewall_notes"
    ///    },
    ///    "scope": {
    ///      "description": "All zones owned by the user will have the rule
    /// applied.",
    ///      "readOnly": true,
    ///      "type": "object",
    ///      "properties": {
    ///        "email": {
    ///          "$ref": "#/components/schemas/firewall_email"
    ///        },
    ///        "id": {
    ///          "$ref": "#/components/schemas/firewall_identifier"
    ///        },
    ///        "type": {
    ///          "description": "Defines the scope of the rule.",
    ///          "readOnly": true,
    ///          "examples": [
    ///            "user"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "user",
    ///            "organization"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallResponseSingleResult {
        ///The available actions that a rule can apply to a matched request.
        pub allowed_modes: ::std::vec::Vec<FirewallSchemasMode>,
        pub configuration: FirewallConfiguration,
        ///The timestamp of when the rule was created.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub id: FirewallSchemasIdentifier,
        pub mode: FirewallSchemasMode,
        ///The timestamp of when the rule was last modified.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<FirewallNotes>,
        pub scope: FirewallResponseSingleResultScope,
    }

    impl FirewallResponseSingleResult {
        pub fn builder() -> crate::firewall::builder::FirewallResponseSingleResult {
            Default::default()
        }
    }

    ///All zones owned by the user will have the rule applied.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "All zones owned by the user will have the rule
    /// applied.",
    ///  "readOnly": true,
    ///  "type": "object",
    ///  "properties": {
    ///    "email": {
    ///      "$ref": "#/components/schemas/firewall_email"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_identifier"
    ///    },
    ///    "type": {
    ///      "description": "Defines the scope of the rule.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "user"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "user",
    ///        "organization"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallResponseSingleResultScope {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub email: ::std::option::Option<FirewallEmail>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallIdentifier>,
        ///Defines the scope of the rule.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<FirewallResponseSingleResultScopeType>,
    }

    impl ::std::default::Default for FirewallResponseSingleResultScope {
        fn default() -> Self {
            Self {
                email: Default::default(),
                id: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl FirewallResponseSingleResultScope {
        pub fn builder() -> crate::firewall::builder::FirewallResponseSingleResultScope {
            Default::default()
        }
    }

    ///`FirewallResultInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "count": {
    ///      "description": "Defines the total number of results for the
    /// requested service.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "page": {
    ///      "description": "Defines the current page within paginated list of
    /// results.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "per_page": {
    ///      "description": "Defines the number of results per page of
    /// results.",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "total_count": {
    ///      "description": "Defines the total results available without any
    /// search parameters.",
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
    pub struct FirewallResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for FirewallResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl FirewallResultInfo {
        pub fn builder() -> crate::firewall::builder::FirewallResultInfo {
            Default::default()
        }
    }

    ///Specifies that, when a WAF rule matches, its configured action will be
    /// replaced by the action configured in this object.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specifies that, when a WAF rule matches, its configured
    /// action will be replaced by the action configured in this object.",
    ///  "type": "object",
    ///  "properties": {
    ///    "block": {
    ///      "$ref": "#/components/schemas/firewall_waf_rewrite_action"
    ///    },
    ///    "challenge": {
    ///      "$ref": "#/components/schemas/firewall_waf_rewrite_action"
    ///    },
    ///    "disable": {
    ///      "$ref": "#/components/schemas/firewall_waf_rewrite_action"
    ///    },
    ///    "simulate": {
    ///      "$ref": "#/components/schemas/firewall_waf_rewrite_action"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRewriteAction {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub block: ::std::option::Option<FirewallWafRewriteAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub challenge: ::std::option::Option<FirewallWafRewriteAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub disable: ::std::option::Option<FirewallWafRewriteAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub simulate: ::std::option::Option<FirewallWafRewriteAction>,
    }

    impl ::std::default::Default for FirewallRewriteAction {
        fn default() -> Self {
            Self {
                block: Default::default(),
                challenge: Default::default(),
                disable: Default::default(),
                simulate: Default::default(),
            }
        }
    }

    impl FirewallRewriteAction {
        pub fn builder() -> crate::firewall::builder::FirewallRewriteAction {
            Default::default()
        }
    }

    ///`FirewallRule`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "allowed_modes",
    ///    "configuration",
    ///    "id",
    ///    "mode"
    ///  ],
    ///  "properties": {
    ///    "allowed_modes": {
    ///      "description": "The available actions that a rule can apply to a
    /// matched request.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        [
    ///          "whitelist",
    ///          "block",
    ///          "challenge",
    ///          "js_challenge",
    ///          "managed_challenge"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/firewall_schemas-mode"
    ///      }
    ///    },
    ///    "configuration": {
    ///      "$ref": "#/components/schemas/firewall_configuration"
    ///    },
    ///    "created_on": {
    ///      "description": "The timestamp of when the rule was created.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_schemas-identifier"
    ///    },
    ///    "mode": {
    ///      "$ref": "#/components/schemas/firewall_schemas-mode"
    ///    },
    ///    "modified_on": {
    ///      "description": "The timestamp of when the rule was last modified.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "2014-01-01T05:20:00.12345Z"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "notes": {
    ///      "$ref": "#/components/schemas/firewall_notes"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRule {
        ///The available actions that a rule can apply to a matched request.
        pub allowed_modes: ::std::vec::Vec<FirewallSchemasMode>,
        pub configuration: FirewallConfiguration,
        ///The timestamp of when the rule was created.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub id: FirewallSchemasIdentifier,
        pub mode: FirewallSchemasMode,
        ///The timestamp of when the rule was last modified.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<FirewallNotes>,
    }

    impl FirewallRule {
        pub fn builder() -> crate::firewall::builder::FirewallRule {
            Default::default()
        }
    }

    ///`FirewallRuleCollectionResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/firewall_rule"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRuleCollectionResponse {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<FirewallRule>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallRuleCollectionResponse {
        pub fn builder() -> crate::firewall::builder::FirewallRuleCollectionResponse {
            Default::default()
        }
    }

    ///Unique identifier for a rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Unique identifier for a rule.",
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
    pub struct FirewallRuleIdentifier(::std::string::String);

    impl ::std::ops::Deref for FirewallRuleIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallRuleIdentifier> for ::std::string::String {
        fn from(value: FirewallRuleIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallRuleIdentifier {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallRuleIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallRuleIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallRuleIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallRuleIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallRuleSingleIdResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "id": {
    ///              "$ref": "#/components/schemas/firewall_schemas-identifier"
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
    pub struct FirewallRuleSingleIdResponse {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallRuleSingleIdResponseResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallRuleSingleIdResponse {
        pub fn builder() -> crate::firewall::builder::FirewallRuleSingleIdResponse {
            Default::default()
        }
    }

    ///`FirewallRuleSingleIdResponseResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_schemas-identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRuleSingleIdResponseResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallSchemasIdentifier>,
    }

    impl ::std::default::Default for FirewallRuleSingleIdResponseResult {
        fn default() -> Self {
            Self {
                id: Default::default(),
            }
        }
    }

    impl FirewallRuleSingleIdResponseResult {
        pub fn builder() -> crate::firewall::builder::FirewallRuleSingleIdResponseResult {
            Default::default()
        }
    }

    ///`FirewallRuleSingleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/firewall_rule"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRuleSingleResponse {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallRule,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallRuleSingleResponse {
        pub fn builder() -> crate::firewall::builder::FirewallRuleSingleResponse {
            Default::default()
        }
    }

    ///An object that allows you to override the action of specific WAF rules.
    /// Each key of this object must be the ID of a WAF rule, and each value
    /// must be a valid WAF action. Unless you are disabling a rule, ensure that
    /// you also enable the rule group that this WAF rule belongs to. When
    /// creating a new URI-based WAF override, you must provide a `groups`
    /// object or a `rules` object.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An object that allows you to override the action of
    /// specific WAF rules. Each key of this object must be the ID of a WAF
    /// rule, and each value must be a valid WAF action. Unless you are
    /// disabling a rule, ensure that you also enable the rule group that this
    /// WAF rule belongs to. When creating a new URI-based WAF override, you
    /// must provide a `groups` object or a `rules` object.",
    ///  "examples": [
    ///    {
    ///      "100015": "disable"
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "examples": [
    ///      "default"
    ///    ],
    ///    "allOf": [
    ///      {
    ///        "$ref": "#/components/schemas/firewall_waf_action"
    ///      }
    ///    ]
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallRules(
        pub ::std::collections::HashMap<::std::string::String, FirewallWafAction>,
    );

    impl ::std::ops::Deref for FirewallRules {
        type Target = ::std::collections::HashMap<::std::string::String, FirewallWafAction>;
        fn deref(&self) -> &::std::collections::HashMap<::std::string::String, FirewallWafAction> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallRules>
        for ::std::collections::HashMap<::std::string::String, FirewallWafAction>
    {
        fn from(value: FirewallRules) -> Self {
            value.0
        }
    }

    ///`FirewallRulesDeleteAFirewallRuleBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "delete_filter_if_unused": {
    ///      "$ref": "#/components/schemas/firewall_delete_filter_if_unused"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRulesDeleteAFirewallRuleBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delete_filter_if_unused: ::std::option::Option<FirewallDeleteFilterIfUnused>,
    }

    impl ::std::default::Default for FirewallRulesDeleteAFirewallRuleBody {
        fn default() -> Self {
            Self {
                delete_filter_if_unused: Default::default(),
            }
        }
    }

    impl FirewallRulesDeleteAFirewallRuleBody {
        pub fn builder() -> crate::firewall::builder::FirewallRulesDeleteAFirewallRuleBody {
            Default::default()
        }
    }

    ///`FirewallRulesUpdatePriorityOfAFirewallRuleBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_components-schemas-identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallRulesUpdatePriorityOfAFirewallRuleBody {
        pub id: FirewallComponentsSchemasIdentifier,
    }

    impl FirewallRulesUpdatePriorityOfAFirewallRuleBody {
        pub fn builder() -> crate::firewall::builder::FirewallRulesUpdatePriorityOfAFirewallRuleBody {
            Default::default()
        }
    }

    ///`FirewallSchemasCidrConfiguration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "An IP address range configuration.",
    ///  "type": "object",
    ///  "properties": {
    ///    "target": {
    ///      "description": "The configuration target. You must set the target
    /// to `ip_range` when specifying an IP address range in the Zone Lockdown
    /// rule.",
    ///      "examples": [
    ///        "ip_range"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "ip_range"
    ///      ]
    ///    },
    ///    "value": {
    ///      "description": "The IP address range to match. You can only use
    /// prefix lengths `/16` and `/24`.",
    ///      "examples": [
    ///        "198.51.100.4/16"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallSchemasCidrConfiguration {
        ///The configuration target. You must set the target to `ip_range` when
        /// specifying an IP address range in the Zone Lockdown rule.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<FirewallSchemasCidrConfigurationTarget>,
        ///The IP address range to match. You can only use prefix lengths `/16`
        /// and `/24`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallSchemasCidrConfiguration {
        fn default() -> Self {
            Self {
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallSchemasCidrConfiguration {
        pub fn builder() -> crate::firewall::builder::FirewallSchemasCidrConfiguration {
            Default::default()
        }
    }

    ///The configuration object for the current rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The configuration object for the current rule.",
    ///  "type": "object",
    ///  "properties": {
    ///    "target": {
    ///      "description": "The configuration target for this rule. You must
    /// set the target to `ua` for User Agent Blocking rules.",
    ///      "examples": [
    ///        "ua"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "value": {
    ///      "description": "The exact user agent string to match. This value
    /// will be compared to the received `User-Agent` HTTP header value.",
    ///      "examples": [
    ///        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_12_5) AppleWebKit/603.2.4 (KHTML, like Gecko) Version/10.1.1 Safari/603.2.4"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallSchemasConfiguration {
        ///The configuration target for this rule. You must set the target to
        /// `ua` for User Agent Blocking rules.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        ///The exact user agent string to match. This value will be compared to
        /// the received `User-Agent` HTTP header value.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallSchemasConfiguration {
        fn default() -> Self {
            Self {
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallSchemasConfiguration {
        pub fn builder() -> crate::firewall::builder::FirewallSchemasConfiguration {
            Default::default()
        }
    }

    ///The unique identifier of the IP Access rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique identifier of the IP Access rule.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "92f17202ed8bd63d69a66b86a49a8f6b"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallSchemasIdentifier(::std::string::String);

    impl ::std::ops::Deref for FirewallSchemasIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallSchemasIdentifier> for ::std::string::String {
        fn from(value: FirewallSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallSchemasIdentifier {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallSchemasIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallSchemasIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallSchemasIdentifier {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallSchemasIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallSchemasIpConfiguration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "An IP address configuration.",
    ///  "type": "object",
    ///  "properties": {
    ///    "target": {
    ///      "description": "The configuration target. You must set the target
    /// to `ip` when specifying an IP address in the Zone Lockdown rule.",
    ///      "examples": [
    ///        "ip"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "ip"
    ///      ]
    ///    },
    ///    "value": {
    ///      "description": "The IP address to match. This address will be
    /// compared to the IP address of incoming requests.",
    ///      "examples": [
    ///        "198.51.100.4"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallSchemasIpConfiguration {
        ///The configuration target. You must set the target to `ip` when
        /// specifying an IP address in the Zone Lockdown rule.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<FirewallSchemasIpConfigurationTarget>,
        ///The IP address to match. This address will be compared to the IP
        /// address of incoming requests.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallSchemasIpConfiguration {
        fn default() -> Self {
            Self {
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallSchemasIpConfiguration {
        pub fn builder() -> crate::firewall::builder::FirewallSchemasIpConfiguration {
            Default::default()
        }
    }

    ///When true, indicates that the rule is currently paused.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When true, indicates that the rule is currently
    /// paused.",
    ///  "examples": [
    ///    false
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallSchemasPaused(pub bool);

    impl ::std::ops::Deref for FirewallSchemasPaused {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallSchemasPaused> for bool {
        fn from(value: FirewallSchemasPaused) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for FirewallSchemasPaused {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallSchemasPaused {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallSchemasPaused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallSchemasPaused {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallSchemasPaused {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallSchemasPriority`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The priority of the rule to control the processing
    /// order. A lower number indicates higher priority. If not provided, any
    /// rules with a configured priority will be processed before rules without
    /// a priority.",
    ///  "examples": [
    ///    5
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallSchemasPriority(pub f64);

    impl ::std::ops::Deref for FirewallSchemasPriority {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallSchemasPriority> for f64 {
        fn from(value: FirewallSchemasPriority) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for FirewallSchemasPriority {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallSchemasPriority {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallSchemasPriority {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallSchemasPriority {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallSchemasPriority {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///A short reference tag. Allows you to select related filters.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A short reference tag. Allows you to select related
    /// filters.",
    ///  "examples": [
    ///    "FIL-100"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 50
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallSchemasRef(::std::string::String);

    impl ::std::ops::Deref for FirewallSchemasRef {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallSchemasRef> for ::std::string::String {
        fn from(value: FirewallSchemasRef) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallSchemasRef {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 50usize {
                return Err("longer than 50 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallSchemasRef {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallSchemasRef {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallSchemasRef {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallSchemasRef {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`FirewallSchemasRule`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_rule"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "scope": {
    ///          "description": "All zones owned by the user will have the rule
    /// applied.",
    ///          "readOnly": true,
    ///          "type": "object",
    ///          "properties": {
    ///            "email": {
    ///              "$ref": "#/components/schemas/firewall_email"
    ///            },
    ///            "id": {
    ///              "$ref": "#/components/schemas/firewall_identifier"
    ///            },
    ///            "type": {
    ///              "description": "Defines the scope of the rule.",
    ///              "readOnly": true,
    ///              "examples": [
    ///                "user"
    ///              ],
    ///              "type": "string",
    ///              "enum": [
    ///                "user",
    ///                "organization"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "required": [
    ///    "allowed_modes",
    ///    "configuration",
    ///    "id",
    ///    "mode",
    ///    "scope"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallSchemasRule {
        ///The available actions that a rule can apply to a matched request.
        pub allowed_modes: ::std::vec::Vec<FirewallSchemasMode>,
        pub configuration: FirewallConfiguration,
        ///The timestamp of when the rule was created.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub id: FirewallSchemasIdentifier,
        pub mode: FirewallSchemasMode,
        ///The timestamp of when the rule was last modified.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified_on: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<FirewallNotes>,
        pub scope: FirewallSchemasRuleScope,
    }

    impl FirewallSchemasRule {
        pub fn builder() -> crate::firewall::builder::FirewallSchemasRule {
            Default::default()
        }
    }

    ///All zones owned by the user will have the rule applied.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "All zones owned by the user will have the rule
    /// applied.",
    ///  "readOnly": true,
    ///  "type": "object",
    ///  "properties": {
    ///    "email": {
    ///      "$ref": "#/components/schemas/firewall_email"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/firewall_identifier"
    ///    },
    ///    "type": {
    ///      "description": "Defines the scope of the rule.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "user"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "user",
    ///        "organization"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallSchemasRuleScope {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub email: ::std::option::Option<FirewallEmail>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<FirewallIdentifier>,
        ///Defines the scope of the rule.
        #[serde(
            rename = "type",
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub type_: ::std::option::Option<FirewallSchemasRuleScopeType>,
    }

    impl ::std::default::Default for FirewallSchemasRuleScope {
        fn default() -> Self {
            Self {
                email: Default::default(),
                id: Default::default(),
                type_: Default::default(),
            }
        }
    }

    impl FirewallSchemasRuleScope {
        pub fn builder() -> crate::firewall::builder::FirewallSchemasRuleScope {
            Default::default()
        }
    }

    ///The URLs to include in the rule definition. You can use wildcards. Each
    /// entered URL will be escaped before use, which means you can only use
    /// simple wildcard patterns.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The URLs to include in the rule definition. You can use
    /// wildcards. Each entered URL will be escaped before use, which means you
    /// can only use simple wildcard patterns.",
    ///  "type": "array",
    ///  "items": {
    ///    "examples": [
    ///      "api.mysite.com/some/endpoint*"
    ///    ],
    ///    "type": "string",
    ///    "x-auditable": true
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallSchemasUrls(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for FirewallSchemasUrls {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallSchemasUrls> for ::std::vec::Vec<::std::string::String> {
        fn from(value: FirewallSchemasUrls) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for FirewallSchemasUrls {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///The HTTP schemes to match. You can specify one scheme (`['HTTPS']`),
    /// both schemes (`['HTTP','HTTPS']`), or all schemes (`['_ALL_']`). This
    /// field is optional.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The HTTP schemes to match. You can specify one scheme
    /// (`['HTTPS']`), both schemes (`['HTTP','HTTPS']`), or all schemes
    /// (`['_ALL_']`). This field is optional.",
    ///  "examples": [
    ///    [
    ///      "HTTP",
    ///      "HTTPS"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "description": "An HTTP scheme or `_ALL_` to indicate all schemes.",
    ///    "examples": [
    ///      "HTTPS"
    ///    ],
    ///    "type": "string"
    ///  },
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallSchemes(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for FirewallSchemes {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallSchemes> for ::std::vec::Vec<::std::string::String> {
        fn from(value: FirewallSchemes) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for FirewallSchemes {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`FirewallThreshold`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The threshold that will trigger the configured
    /// mitigation action. Configure this value along with the `period` property
    /// to establish a threshold per period.",
    ///  "examples": [
    ///    60
    ///  ],
    ///  "type": "number",
    ///  "minimum": 1.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallThreshold(pub f64);

    impl ::std::ops::Deref for FirewallThreshold {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallThreshold> for f64 {
        fn from(value: FirewallThreshold) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for FirewallThreshold {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallThreshold {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallThreshold {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallThreshold {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallThreshold {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallTimeout`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The time in seconds during which Cloudflare will perform the mitigation action. Must be an integer value greater than or equal to the period.\nNotes: If \"mode\" is \"challenge\", \"managed_challenge\", or \"js_challenge\", Cloudflare will use the zone's Challenge Passage time and you should not provide this value.",
    ///  "examples": [
    ///    86400
    ///  ],
    ///  "type": "number",
    ///  "maximum": 86400.0,
    ///  "minimum": 1.0,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallTimeout(pub f64);

    impl ::std::ops::Deref for FirewallTimeout {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallTimeout> for f64 {
        fn from(value: FirewallTimeout) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for FirewallTimeout {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for FirewallTimeout {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallTimeout {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for FirewallTimeout {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for FirewallTimeout {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`FirewallUaConfiguration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "A user agent configuration.",
    ///  "type": "object",
    ///  "properties": {
    ///    "target": {
    ///      "description": "The configuration target. You must set the target
    /// to `ua` when specifying a user agent in the rule.",
    ///      "examples": [
    ///        "ua"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "ua"
    ///      ]
    ///    },
    ///    "value": {
    ///      "description": "the user agent to exactly match",
    ///      "examples": [
    ///        "Mozilla/4.0 (compatible; MSIE 6.0; Windows NT 5.1; SV1)"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallUaConfiguration {
        ///The configuration target. You must set the target to `ua` when
        /// specifying a user agent in the rule.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<FirewallUaConfigurationTarget>,
        ///the user agent to exactly match
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub value: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FirewallUaConfiguration {
        fn default() -> Self {
            Self {
                target: Default::default(),
                value: Default::default(),
            }
        }
    }

    impl FirewallUaConfiguration {
        pub fn builder() -> crate::firewall::builder::FirewallUaConfiguration {
            Default::default()
        }
    }

    ///The URL pattern to match, composed of a host and a path such as
    /// `example.org/path*`. Normalization is applied before the pattern is
    /// matched. `*` wildcards are expanded to match applicable traffic. Query
    /// strings are not matched. Set the value to `*` to match all traffic to
    /// your zone.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The URL pattern to match, composed of a host and a path
    /// such as `example.org/path*`. Normalization is applied before the pattern
    /// is matched. `*` wildcards are expanded to match applicable traffic.
    /// Query strings are not matched. Set the value to `*` to match all traffic
    /// to your zone.",
    ///  "examples": [
    ///    "*.example.org/path*"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 1024,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct FirewallUrl(::std::string::String);

    impl ::std::ops::Deref for FirewallUrl {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallUrl> for ::std::string::String {
        fn from(value: FirewallUrl) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for FirewallUrl {
        type Err = crate::firewall::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            if value.chars().count() > 1024usize {
                return Err("longer than 1024 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for FirewallUrl {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for FirewallUrl {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for FirewallUrl {
        type Error = crate::firewall::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::firewall::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for FirewallUrl {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::firewall::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The URLs to include in the current WAF override. You can use wildcards.
    /// Each entered URL will be escaped before use, which means you can only
    /// use simple wildcard patterns.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The URLs to include in the current WAF override. You
    /// can use wildcards. Each entered URL will be escaped before use, which
    /// means you can only use simple wildcard patterns.",
    ///  "type": "array",
    ///  "items": {
    ///    "examples": [
    ///      "shop.example.com/*"
    ///    ],
    ///    "type": "string",
    ///    "x-auditable": true
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FirewallUrls(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for FirewallUrls {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<FirewallUrls> for ::std::vec::Vec<::std::string::String> {
        fn from(value: FirewallUrls) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for FirewallUrls {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`FirewallZonelockdown`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "configurations",
    ///    "created_on",
    ///    "description",
    ///    "id",
    ///    "modified_on",
    ///    "paused",
    ///    "urls"
    ///  ],
    ///  "properties": {
    ///    "configurations": {
    ///      "$ref": "#/components/schemas/firewall_configurations"
    ///    },
    ///    "created_on": {
    ///      "$ref": "#/components/schemas/firewall_created_on"
    ///    },
    ///    "description": {
    ///      "$ref":
    /// "#/components/schemas/firewall_lockdowns_components-schemas-description"
    ///    },
    ///    "id": {
    ///      "$ref":
    /// "#/components/schemas/firewall_lockdowns_components-schemas-id"
    ///    },
    ///    "modified_on": {
    ///      "$ref": "#/components/schemas/firewall_modified_on"
    ///    },
    ///    "paused": {
    ///      "$ref": "#/components/schemas/firewall_schemas-paused"
    ///    },
    ///    "urls": {
    ///      "$ref": "#/components/schemas/firewall_schemas-urls"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct FirewallZonelockdown {
        pub configurations: FirewallConfigurations,
        pub created_on: FirewallCreatedOn,
        pub description: FirewallLockdownsComponentsSchemasDescription,
        pub id: FirewallLockdownsComponentsSchemasId,
        pub modified_on: FirewallModifiedOn,
        pub paused: FirewallSchemasPaused,
        pub urls: FirewallSchemasUrls,
    }

    impl FirewallZonelockdown {
        pub fn builder() -> crate::firewall::builder::FirewallZonelockdown {
            Default::default()
        }
    }

    ///`FirewallZonelockdownResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-collection"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/firewall_zonelockdown"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallZonelockdownResponseCollection {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: ::std::vec::Vec<FirewallZonelockdown>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<FirewallResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallZonelockdownResponseCollection {
        pub fn builder() -> crate::firewall::builder::FirewallZonelockdownResponseCollection {
            Default::default()
        }
    }

    ///`FirewallZonelockdownResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/firewall_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/firewall_zonelockdown"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FirewallZonelockdownResponseSingle {
        pub errors: FirewallMessages,
        pub messages: FirewallMessages,
        pub result: FirewallZonelockdown,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl FirewallZonelockdownResponseSingle {
        pub fn builder() -> crate::firewall::builder::FirewallZonelockdownResponseSingle {
            Default::default()
        }
    }
