use crate::dlp::types::*;

    ///`DlpAddinAccountMapping`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "addin_identifier_token",
    ///    "auth_requirements"
    ///  ],
    ///  "properties": {
    ///    "addin_identifier_token": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "auth_requirements": {
    ///      "$ref": "#/components/schemas/dlp_AddinAuth"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpAddinAccountMapping {
        pub addin_identifier_token: ::uuid::Uuid,
        pub auth_requirements: DlpAddinAuth,
    }

    impl DlpAddinAccountMapping {
        pub fn builder() -> crate::dlp::builder::DlpAddinAccountMapping {
            Default::default()
        }
    }

    ///`DlpAddinAuth`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "allowed_microsoft_organizations",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "allowed_microsoft_organizations": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "Org"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "NoAuth"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(tag = "type", content = "allowed_microsoft_organizations")]
    pub enum DlpAddinAuth {
        Org(::std::vec::Vec<::std::string::String>),
        NoAuth,
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for DlpAddinAuth {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self::Org(value)
        }
    }

    ///`DlpApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dlp_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result_info": {
    ///          "type": "object",
    ///          "properties": {
    ///            "count": {
    ///              "description": "Total number of results for the requested
    /// service.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number"
    ///            },
    ///            "page": {
    ///              "description": "Current page within paginated list of
    /// results.",
    ///              "examples": [
    ///                1
    ///              ],
    ///              "type": "number"
    ///            },
    ///            "per_page": {
    ///              "description": "Number of results per page of results.",
    ///              "examples": [
    ///                20
    ///              ],
    ///              "type": "number"
    ///            },
    ///            "total_count": {
    ///              "description": "Total results available without any search
    /// parameters.",
    ///              "examples": [
    ///                2000
    ///              ],
    ///              "type": "number"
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
    pub struct DlpApiResponseCollection {
        pub errors: DlpMessages,
        pub messages: DlpMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<DlpApiResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DlpApiResponseCollection {
        pub fn builder() -> crate::dlp::builder::DlpApiResponseCollection {
            Default::default()
        }
    }

    ///`DlpApiResponseCollectionResultInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "count": {
    ///      "description": "Total number of results for the requested
    /// service.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "page": {
    ///      "description": "Current page within paginated list of results.",
    ///      "examples": [
    ///        1
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "per_page": {
    ///      "description": "Number of results per page of results.",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "number"
    ///    },
    ///    "total_count": {
    ///      "description": "Total results available without any search
    /// parameters.",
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
    pub struct DlpApiResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for DlpApiResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl DlpApiResponseCollectionResultInfo {
        pub fn builder() -> crate::dlp::builder::DlpApiResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`DlpApiResponseCommon`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "errors",
    ///    "messages",
    ///    "success"
    ///  ],
    ///  "properties": {
    ///    "errors": {
    ///      "$ref": "#/components/schemas/dlp_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/dlp_messages"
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
    pub struct DlpApiResponseCommon {
        pub errors: DlpMessages,
        pub messages: DlpMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DlpApiResponseCommon {
        pub fn builder() -> crate::dlp::builder::DlpApiResponseCommon {
            Default::default()
        }
    }

    ///`DlpApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/dlp_messages"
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
    ///          "$ref": "#/components/schemas/dlp_messages"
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
    pub struct DlpApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<DlpApiResponseCommonFailureErrorsItem>,
        pub messages: DlpMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl DlpApiResponseCommonFailure {
        pub fn builder() -> crate::dlp::builder::DlpApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`DlpApiResponseCommonFailureErrorsItem`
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
    ///    "documentation_url": {
    ///      "type": "string"
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    },
    ///    "source": {
    ///      "type": "object",
    ///      "properties": {
    ///        "pointer": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DlpApiResponseCommonFailureErrorsItemSource>,
    }

    impl DlpApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::dlp::builder::DlpApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`DlpApiResponseCommonFailureErrorsItemSource`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "pointer": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DlpApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DlpApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::dlp::builder::DlpApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`DlpApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dlp_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DlpApiResponseSingle(pub DlpApiResponseCommon);

    impl ::std::ops::Deref for DlpApiResponseSingle {
        type Target = DlpApiResponseCommon;
        fn deref(&self) -> &DlpApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<DlpApiResponseSingle> for DlpApiResponseCommon {
        fn from(value: DlpApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<DlpApiResponseCommon> for DlpApiResponseSingle {
        fn from(value: DlpApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`DlpBehavior`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "description",
    ///    "enabled",
    ///    "name",
    ///    "risk_level"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "risk_level": {
    ///      "$ref": "#/components/schemas/dlp_RiskLevel"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpBehavior {
        pub description: ::std::string::String,
        pub enabled: bool,
        pub name: ::std::string::String,
        pub risk_level: DlpRiskLevel,
    }

    impl DlpBehavior {
        pub fn builder() -> crate::dlp::builder::DlpBehavior {
            Default::default()
        }
    }

    ///`DlpBehaviors`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "behaviors"
    ///  ],
    ///  "properties": {
    ///    "behaviors": {
    ///      "type": "object",
    ///      "additionalProperties": {
    ///        "$ref": "#/components/schemas/dlp_Behavior"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpBehaviors {
        pub behaviors: ::std::collections::HashMap<::std::string::String, DlpBehavior>,
    }

    impl DlpBehaviors {
        pub fn builder() -> crate::dlp::builder::DlpBehaviors {
            Default::default()
        }
    }

    ///Scan the context of predefined entries to only return matches surrounded
    /// by keywords.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Scan the context of predefined entries to only return
    /// matches surrounded by keywords.",
    ///  "deprecated": true,
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "skip"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "description": "If true, scan the context of predefined entries to
    /// only return matches surrounded by keywords.",
    ///      "type": "boolean"
    ///    },
    ///    "skip": {
    ///      "$ref": "#/components/schemas/dlp_SkipConfig"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpContextAwareness {
        ///If true, scan the context of predefined entries to only return
        /// matches surrounded by keywords.
        pub enabled: bool,
        pub skip: DlpSkipConfig,
    }

    impl DlpContextAwareness {
        pub fn builder() -> crate::dlp::builder::DlpContextAwareness {
            Default::default()
        }
    }

    ///`DlpCreateEmailRule`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "action",
    ///    "conditions",
    ///    "enabled",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/dlp_EmailRuleAction"
    ///    },
    ///    "conditions": {
    ///      "description": "Triggered if all conditions match.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_EmailRuleCondition"
    ///      }
    ///    },
    ///    "description": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpCreateEmailRule {
        pub action: DlpEmailRuleAction,
        ///Triggered if all conditions match.
        pub conditions: ::std::vec::Vec<DlpEmailRuleCondition>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub enabled: bool,
        pub name: ::std::string::String,
    }

    impl DlpCreateEmailRule {
        pub fn builder() -> crate::dlp::builder::DlpCreateEmailRule {
            Default::default()
        }
    }

    ///`DlpCreateIntegrationBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "integration_type",
    ///    "tenant_url"
    ///  ],
    ///  "properties": {
    ///    "integration_type": {
    ///      "$ref": "#/components/schemas/dlp_RiskScoreIntegrationType"
    ///    },
    ///    "reference_id": {
    ///      "description": "A reference id that can be supplied by the client. Currently this should be set to the Access-Okta IDP ID (a UUIDv4).\nhttps://developers.cloudflare.com/api/operations/access-identity-providers-get-an-access-identity-provider",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "tenant_url": {
    ///      "description": "The base url of the tenant, e.g. \"https://tenant.okta.com\".",
    ///      "type": "string",
    ///      "format": "uri"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpCreateIntegrationBody {
        pub integration_type: DlpRiskScoreIntegrationType,
        ///A reference id that can be supplied by the client. Currently this
        /// should be set to the Access-Okta IDP ID (a UUIDv4). https://developers.cloudflare.com/api/operations/access-identity-providers-get-an-access-identity-provider
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference_id: ::std::option::Option<::std::string::String>,
        ///The base url of the tenant, e.g. "https://tenant.okta.com".
        pub tenant_url: ::std::string::String,
    }

    impl DlpCreateIntegrationBody {
        pub fn builder() -> crate::dlp::builder::DlpCreateIntegrationBody {
            Default::default()
        }
    }

    ///`DlpCustomEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "enabled",
    ///    "id",
    ///    "name",
    ///    "pattern",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "enabled": {
    ///      "deprecated": true,
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "pattern": {
    ///      "$ref": "#/components/schemas/dlp_Pattern"
    ///    },
    ///    "profile_id": {
    ///      "deprecated": true,
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "format": "uuid"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpCustomEntry {
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub enabled: bool,
        pub id: ::uuid::Uuid,
        pub name: ::std::string::String,
        pub pattern: DlpPattern,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub profile_id: ::std::option::Option<::uuid::Uuid>,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl DlpCustomEntry {
        pub fn builder() -> crate::dlp::builder::DlpCustomEntry {
            Default::default()
        }
    }

    ///`DlpCustomEntryUpdate`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dlp_CustomEntryUpdateType"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "enabled"
    ///      ],
    ///      "properties": {
    ///        "enabled": {
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpCustomEntryUpdate {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub enabled: bool,
        pub name: ::std::string::String,
        pub pattern: DlpPattern,
    }

    impl DlpCustomEntryUpdate {
        pub fn builder() -> crate::dlp::builder::DlpCustomEntryUpdate {
            Default::default()
        }
    }

    ///`DlpCustomEntryUpdateType`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "name",
    ///    "pattern"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "pattern": {
    ///      "$ref": "#/components/schemas/dlp_Pattern"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpCustomEntryUpdateType {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub name: ::std::string::String,
        pub pattern: DlpPattern,
    }

    impl DlpCustomEntryUpdateType {
        pub fn builder() -> crate::dlp::builder::DlpCustomEntryUpdateType {
            Default::default()
        }
    }

    ///`DlpCustomProfile`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "allowed_match_count",
    ///    "created_at",
    ///    "id",
    ///    "name",
    ///    "ocr_enabled",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "ai_context_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "allowed_match_count": {
    ///      "description": "Related DLP policies will trigger when the match
    /// count exceeds the number set.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "maximum": 1000.0,
    ///      "minimum": 0.0
    ///    },
    ///    "confidence_threshold": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_Confidence"
    ///        }
    ///      ]
    ///    },
    ///    "context_awareness": {
    ///      "$ref": "#/components/schemas/dlp_ContextAwareness"
    ///    },
    ///    "created_at": {
    ///      "description": "When the profile was created.",
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "description": "The description of the profile.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "entries": {
    ///      "deprecated": true,
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_Entry"
    ///      },
    ///      "x-stainless-skip": [
    ///        "terraform"
    ///      ]
    ///    },
    ///    "id": {
    ///      "description": "The id of the profile (uuid).",
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "description": "The name of the profile.",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "ocr_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "shared_entries": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_Entry"
    ///      },
    ///      "x-stainless-terraform-configurability": "computed"
    ///    },
    ///    "updated_at": {
    ///      "description": "When the profile was lasted updated.",
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpCustomProfile {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_context_enabled: ::std::option::Option<bool>,
        ///Related DLP policies will trigger when the match count exceeds the
        /// number set.
        pub allowed_match_count: i32,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub confidence_threshold: ::std::option::Option<DlpConfidence>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub context_awareness: ::std::option::Option<DlpContextAwareness>,
        ///When the profile was created.
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///The description of the profile.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub entries: ::std::vec::Vec<DlpEntry>,
        ///The id of the profile (uuid).
        pub id: ::uuid::Uuid,
        ///The name of the profile.
        pub name: ::std::string::String,
        pub ocr_enabled: bool,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub shared_entries: ::std::vec::Vec<DlpEntry>,
        ///When the profile was lasted updated.
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl DlpCustomProfile {
        pub fn builder() -> crate::dlp::builder::DlpCustomProfile {
            Default::default()
        }
    }

    ///`DlpCustomProfileArray`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/dlp_CustomProfile"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DlpCustomProfileArray(pub ::std::vec::Vec<DlpCustomProfile>);

    impl ::std::ops::Deref for DlpCustomProfileArray {
        type Target = ::std::vec::Vec<DlpCustomProfile>;
        fn deref(&self) -> &::std::vec::Vec<DlpCustomProfile> {
            &self.0
        }
    }

    impl ::std::convert::From<DlpCustomProfileArray> for ::std::vec::Vec<DlpCustomProfile> {
        fn from(value: DlpCustomProfileArray) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DlpCustomProfile>> for DlpCustomProfileArray {
        fn from(value: ::std::vec::Vec<DlpCustomProfile>) -> Self {
            Self(value)
        }
    }

    ///`DlpCustomProfileUpdate`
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
    ///    "ai_context_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "allowed_match_count": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "format": "int32"
    ///    },
    ///    "confidence_threshold": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "context_awareness": {
    ///      "$ref": "#/components/schemas/dlp_ContextAwareness"
    ///    },
    ///    "description": {
    ///      "description": "The description of the profile.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "entries": {
    ///      "description": "Custom entries from this profile.\nIf this field is
    /// omitted, entries owned by this profile will not be changed.",
    ///      "deprecated": true,
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_ProfileEntryUpdate"
    ///      }
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "ocr_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "shared_entries": {
    ///      "description": "Other entries, e.g. predefined or integration.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_SharedEntryUpdate"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpCustomProfileUpdate {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_context_enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allowed_match_count: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub confidence_threshold: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub context_awareness: ::std::option::Option<DlpContextAwareness>,
        ///The description of the profile.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Custom entries from this profile.
        ///If this field is omitted, entries owned by this profile will not be
        /// changed.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub entries: ::std::option::Option<::std::vec::Vec<DlpProfileEntryUpdate>>,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ocr_enabled: ::std::option::Option<bool>,
        ///Other entries, e.g. predefined or integration.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub shared_entries: ::std::vec::Vec<DlpSharedEntryUpdate>,
    }

    impl DlpCustomProfileUpdate {
        pub fn builder() -> crate::dlp::builder::DlpCustomProfileUpdate {
            Default::default()
        }
    }

    ///`DlpDataset`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "columns",
    ///    "created_at",
    ///    "encoding_version",
    ///    "id",
    ///    "name",
    ///    "num_cells",
    ///    "secret",
    ///    "status",
    ///    "updated_at",
    ///    "uploads"
    ///  ],
    ///  "properties": {
    ///    "case_sensitive": {
    ///      "type": "boolean"
    ///    },
    ///    "columns": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_DatasetColumn"
    ///      }
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "description": "The description of the dataset.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "encoding_version": {
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "num_cells": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "secret": {
    ///      "type": "boolean"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/dlp_DatasetUploadStatus"
    ///    },
    ///    "updated_at": {
    ///      "description": "Stores when the dataset was last updated.\n\nThis
    /// includes name or description changes as well as uploads.",
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "uploads": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_DatasetUpload"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpDataset {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub case_sensitive: ::std::option::Option<bool>,
        pub columns: ::std::vec::Vec<DlpDatasetColumn>,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///The description of the dataset.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub encoding_version: i32,
        pub id: ::uuid::Uuid,
        pub name: ::std::string::String,
        pub num_cells: i64,
        pub secret: bool,
        pub status: DlpDatasetUploadStatus,
        ///Stores when the dataset was last updated.
        ///
        ///This includes name or description changes as well as uploads.
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub uploads: ::std::vec::Vec<DlpDatasetUpload>,
    }

    impl DlpDataset {
        pub fn builder() -> crate::dlp::builder::DlpDataset {
            Default::default()
        }
    }

    ///`DlpDatasetArray`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/dlp_Dataset"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DlpDatasetArray(pub ::std::vec::Vec<DlpDataset>);

    impl ::std::ops::Deref for DlpDatasetArray {
        type Target = ::std::vec::Vec<DlpDataset>;
        fn deref(&self) -> &::std::vec::Vec<DlpDataset> {
            &self.0
        }
    }

    impl ::std::convert::From<DlpDatasetArray> for ::std::vec::Vec<DlpDataset> {
        fn from(value: DlpDatasetArray) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DlpDataset>> for DlpDatasetArray {
        fn from(value: ::std::vec::Vec<DlpDataset>) -> Self {
            Self(value)
        }
    }

    ///`DlpDatasetColumn`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "entry_id",
    ///    "header_name",
    ///    "num_cells",
    ///    "upload_status"
    ///  ],
    ///  "properties": {
    ///    "entry_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "header_name": {
    ///      "type": "string"
    ///    },
    ///    "num_cells": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "upload_status": {
    ///      "$ref": "#/components/schemas/dlp_DatasetUploadStatus"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpDatasetColumn {
        pub entry_id: ::uuid::Uuid,
        pub header_name: ::std::string::String,
        pub num_cells: i64,
        pub upload_status: DlpDatasetUploadStatus,
    }

    impl DlpDatasetColumn {
        pub fn builder() -> crate::dlp::builder::DlpDatasetColumn {
            Default::default()
        }
    }

    ///`DlpDatasetColumnArray`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/dlp_DatasetColumn"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DlpDatasetColumnArray(pub ::std::vec::Vec<DlpDatasetColumn>);

    impl ::std::ops::Deref for DlpDatasetColumnArray {
        type Target = ::std::vec::Vec<DlpDatasetColumn>;
        fn deref(&self) -> &::std::vec::Vec<DlpDatasetColumn> {
            &self.0
        }
    }

    impl ::std::convert::From<DlpDatasetColumnArray> for ::std::vec::Vec<DlpDatasetColumn> {
        fn from(value: DlpDatasetColumnArray) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DlpDatasetColumn>> for DlpDatasetColumnArray {
        fn from(value: ::std::vec::Vec<DlpDatasetColumn>) -> Self {
            Self(value)
        }
    }

    ///`DlpDatasetCreation`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "dataset",
    ///    "encoding_version",
    ///    "max_cells",
    ///    "version"
    ///  ],
    ///  "properties": {
    ///    "dataset": {
    ///      "$ref": "#/components/schemas/dlp_Dataset"
    ///    },
    ///    "encoding_version": {
    ///      "description": "Encoding version to use for dataset.",
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "max_cells": {
    ///      "type": "integer",
    ///      "format": "int64",
    ///      "minimum": 0.0
    ///    },
    ///    "secret": {
    ///      "description": "The secret to use for Exact Data Match
    /// datasets.\n\nThis is not present in Custom Wordlists.",
    ///      "type": "string",
    ///      "format": "password"
    ///    },
    ///    "version": {
    ///      "description": "The version to use when uploading the dataset.",
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpDatasetCreation {
        pub dataset: DlpDataset,
        ///Encoding version to use for dataset.
        pub encoding_version: i32,
        pub max_cells: i64,
        ///The secret to use for Exact Data Match datasets.
        ///
        ///This is not present in Custom Wordlists.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub secret: ::std::option::Option<::std::string::String>,
        ///The version to use when uploading the dataset.
        pub version: i64,
    }

    impl DlpDatasetCreation {
        pub fn builder() -> crate::dlp::builder::DlpDatasetCreation {
            Default::default()
        }
    }

    ///`DlpDatasetNewVersion`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "encoding_version",
    ///    "max_cells",
    ///    "version"
    ///  ],
    ///  "properties": {
    ///    "case_sensitive": {
    ///      "type": "boolean"
    ///    },
    ///    "columns": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_DatasetColumn"
    ///      }
    ///    },
    ///    "encoding_version": {
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "max_cells": {
    ///      "type": "integer",
    ///      "format": "int64",
    ///      "minimum": 0.0
    ///    },
    ///    "secret": {
    ///      "type": "string",
    ///      "format": "password"
    ///    },
    ///    "version": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpDatasetNewVersion {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub case_sensitive: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub columns: ::std::vec::Vec<DlpDatasetColumn>,
        pub encoding_version: i32,
        pub max_cells: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub secret: ::std::option::Option<::std::string::String>,
        pub version: i64,
    }

    impl DlpDatasetNewVersion {
        pub fn builder() -> crate::dlp::builder::DlpDatasetNewVersion {
            Default::default()
        }
    }

    ///`DlpDatasetUpdate`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "case_sensitive": {
    ///      "description": "Determines if the words should be matched in a
    /// case-sensitive manner.\n\nOnly required for custom word lists.",
    ///      "type": "boolean"
    ///    },
    ///    "description": {
    ///      "description": "The description of the dataset.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "name": {
    ///      "description": "The name of the dataset, must be unique.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpDatasetUpdate {
        ///Determines if the words should be matched in a case-sensitive
        /// manner.
        ///
        ///Only required for custom word lists.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub case_sensitive: ::std::option::Option<bool>,
        ///The description of the dataset.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///The name of the dataset, must be unique.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DlpDatasetUpdate {
        fn default() -> Self {
            Self {
                case_sensitive: Default::default(),
                description: Default::default(),
                name: Default::default(),
            }
        }
    }

    impl DlpDatasetUpdate {
        pub fn builder() -> crate::dlp::builder::DlpDatasetUpdate {
            Default::default()
        }
    }

    ///`DlpDatasetUpload`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "num_cells",
    ///    "status",
    ///    "version"
    ///  ],
    ///  "properties": {
    ///    "num_cells": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/dlp_DatasetUploadStatus"
    ///    },
    ///    "version": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpDatasetUpload {
        pub num_cells: i64,
        pub status: DlpDatasetUploadStatus,
        pub version: i64,
    }

    impl DlpDatasetUpload {
        pub fn builder() -> crate::dlp::builder::DlpDatasetUpload {
            Default::default()
        }
    }

    ///`DlpDocumentFingerprint`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "description",
    ///    "entry_id",
    ///    "id",
    ///    "match_percent",
    ///    "name",
    ///    "status",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "entry_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "file_name": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "match_percent": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/dlp_DatasetUploadStatus"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "version": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpDocumentFingerprint {
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub description: ::std::string::String,
        pub entry_id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub file_name: ::std::option::Option<::std::string::String>,
        pub id: ::uuid::Uuid,
        pub match_percent: i32,
        pub name: ::std::string::String,
        pub status: DlpDatasetUploadStatus,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub version: ::std::option::Option<i64>,
    }

    impl DlpDocumentFingerprint {
        pub fn builder() -> crate::dlp::builder::DlpDocumentFingerprint {
            Default::default()
        }
    }

    ///`DlpDocumentFingerprintArray`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/dlp_DocumentFingerprint"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DlpDocumentFingerprintArray(pub ::std::vec::Vec<DlpDocumentFingerprint>);

    impl ::std::ops::Deref for DlpDocumentFingerprintArray {
        type Target = ::std::vec::Vec<DlpDocumentFingerprint>;
        fn deref(&self) -> &::std::vec::Vec<DlpDocumentFingerprint> {
            &self.0
        }
    }

    impl ::std::convert::From<DlpDocumentFingerprintArray> for ::std::vec::Vec<DlpDocumentFingerprint> {
        fn from(value: DlpDocumentFingerprintArray) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DlpDocumentFingerprint>> for DlpDocumentFingerprintArray {
        fn from(value: ::std::vec::Vec<DlpDocumentFingerprint>) -> Self {
            Self(value)
        }
    }

    ///`DlpDocumentFingerprintEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "enabled",
    ///    "id",
    ///    "name",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpDocumentFingerprintEntry {
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub enabled: bool,
        pub id: ::uuid::Uuid,
        pub name: ::std::string::String,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl DlpDocumentFingerprintEntry {
        pub fn builder() -> crate::dlp::builder::DlpDocumentFingerprintEntry {
            Default::default()
        }
    }

    ///`DlpDocumentFingerprintUpload`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "description",
    ///    "entry_id",
    ///    "file_name",
    ///    "id",
    ///    "match_percent",
    ///    "name",
    ///    "status",
    ///    "updated_at",
    ///    "version"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "entry_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "file_name": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "match_percent": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/dlp_DatasetUploadStatus"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "version": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpDocumentFingerprintUpload {
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub description: ::std::string::String,
        pub entry_id: ::uuid::Uuid,
        pub file_name: ::std::string::String,
        pub id: ::uuid::Uuid,
        pub match_percent: i32,
        pub name: ::std::string::String,
        pub status: DlpDatasetUploadStatus,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub version: i64,
    }

    impl DlpDocumentFingerprintUpload {
        pub fn builder() -> crate::dlp::builder::DlpDocumentFingerprintUpload {
            Default::default()
        }
    }

    ///`DlpEmailRule`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "action",
    ///    "conditions",
    ///    "created_at",
    ///    "enabled",
    ///    "name",
    ///    "priority",
    ///    "rule_id",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/dlp_EmailRuleAction"
    ///    },
    ///    "conditions": {
    ///      "description": "Triggered if all conditions match.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_EmailRuleCondition"
    ///      }
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "priority": {
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "rule_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpEmailRule {
        pub action: DlpEmailRuleAction,
        ///Triggered if all conditions match.
        pub conditions: ::std::vec::Vec<DlpEmailRuleCondition>,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub enabled: bool,
        pub name: ::std::string::String,
        pub priority: i32,
        pub rule_id: ::uuid::Uuid,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl DlpEmailRule {
        pub fn builder() -> crate::dlp::builder::DlpEmailRule {
            Default::default()
        }
    }

    ///`DlpEmailRuleAction`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "action"
    ///      ],
    ///      "properties": {
    ///        "action": {
    ///          "type": "string",
    ///          "enum": [
    ///            "Block"
    ///          ]
    ///        },
    ///        "message": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(tag = "action")]
    pub enum DlpEmailRuleAction {
        Block {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            message: ::std::option::Option<::std::string::String>,
        },
    }

    ///`DlpEmailRuleArray`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/dlp_EmailRule"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DlpEmailRuleArray(pub ::std::vec::Vec<DlpEmailRule>);

    impl ::std::ops::Deref for DlpEmailRuleArray {
        type Target = ::std::vec::Vec<DlpEmailRule>;
        fn deref(&self) -> &::std::vec::Vec<DlpEmailRule> {
            &self.0
        }
    }

    impl ::std::convert::From<DlpEmailRuleArray> for ::std::vec::Vec<DlpEmailRule> {
        fn from(value: DlpEmailRuleArray) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DlpEmailRule>> for DlpEmailRuleArray {
        fn from(value: ::std::vec::Vec<DlpEmailRule>) -> Self {
            Self(value)
        }
    }

    ///`DlpEmailRuleCondition`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "operator",
    ///    "selector",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "operator": {
    ///      "$ref": "#/components/schemas/dlp_EmailRuleOperator"
    ///    },
    ///    "selector": {
    ///      "$ref": "#/components/schemas/dlp_EmailRuleSelector"
    ///    },
    ///    "value": {
    ///      "$ref": "#/components/schemas/dlp_EmailRuleValue"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpEmailRuleCondition {
        pub operator: DlpEmailRuleOperator,
        pub selector: DlpEmailRuleSelector,
        pub value: DlpEmailRuleValue,
    }

    impl DlpEmailRuleCondition {
        pub fn builder() -> crate::dlp::builder::DlpEmailRuleCondition {
            Default::default()
        }
    }

    ///`DlpEmailRuleValue`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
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
    pub enum DlpEmailRuleValue {
        Array(::std::vec::Vec<::std::string::String>),
        String(::std::string::String),
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for DlpEmailRuleValue {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self::Array(value)
        }
    }

    ///`DlpEmpty`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": [
    ///    "object",
    ///    "null"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DlpEmpty(
        pub ::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
    );

    impl ::std::ops::Deref for DlpEmpty {
        type Target =
            ::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>;
        fn deref(
            &self,
        ) -> &::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>
        {
            &self.0
        }
    }

    impl ::std::convert::From<DlpEmpty>
        for ::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    {
        fn from(value: DlpEmpty) -> Self {
            value.0
        }
    }

    ///`DlpEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "title": "Custom Entry",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_CustomEntry"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "custom"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Predefined Entry",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_PredefinedEntry"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "predefined"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Integration Entry",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_IntegrationEntry"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "integration"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Exact Data Entry",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_ExactDataEntry"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "exact_data"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Document Fingerprint Entry",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_DocumentFingerprintEntry"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "document_fingerprint"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Word List Entry",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_WordListEntry"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "word_list"
    ///              ]
    ///            }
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
    pub enum DlpEntry {
        CustomEntry {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            description: ::std::option::Option<::std::string::String>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            pattern: DlpPattern,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            #[serde(rename = "type")]
            type_: CustomEntryType,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        },
        PredefinedEntry {
            confidence: DlpEntryConfidence,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            #[serde(rename = "type")]
            type_: PredefinedEntryType,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            variant: ::std::option::Option<DlpPredefinedEntryVariant>,
        },
        IntegrationEntry {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            #[serde(rename = "type")]
            type_: IntegrationEntryType,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        },
        ExactDataEntry {
            ///Only applies to custom word lists.
            ///Determines if the words should be matched in a case-sensitive
            /// manner Cannot be set to false if secret is true
            case_sensitive: bool,
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            secret: bool,
            #[serde(rename = "type")]
            type_: ExactDataEntryType,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        },
        DocumentFingerprintEntry {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(rename = "type")]
            type_: DocumentFingerprintEntryType,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        },
        WordListEntry {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            #[serde(rename = "type")]
            type_: WordListEntryType,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            word_list: ::serde_json::Value,
        },
    }

    ///`DlpEntryConfidence`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "ai_context_available",
    ///    "available"
    ///  ],
    ///  "properties": {
    ///    "ai_context_available": {
    ///      "description": "Indicates whether this entry has AI remote service
    /// validation.",
    ///      "type": "boolean"
    ///    },
    ///    "available": {
    ///      "description": "Indicates whether this entry has any form of
    /// validation that is not an AI remote service.",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpEntryConfidence {
        ///Indicates whether this entry has AI remote service validation.
        pub ai_context_available: bool,
        ///Indicates whether this entry has any form of validation that is not
        /// an AI remote service.
        pub available: bool,
    }

    impl DlpEntryConfidence {
        pub fn builder() -> crate::dlp::builder::DlpEntryConfidence {
            Default::default()
        }
    }

    ///`DlpEntryOfNewProfile`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dlp_NewCustomEntry"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dlp_NewWordListEntry"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DlpEntryOfNewProfile {
        CustomEntry(DlpNewCustomEntry),
        WordListEntry(DlpNewWordListEntry),
    }

    impl ::std::convert::From<DlpNewCustomEntry> for DlpEntryOfNewProfile {
        fn from(value: DlpNewCustomEntry) -> Self {
            Self::CustomEntry(value)
        }
    }

    impl ::std::convert::From<DlpNewWordListEntry> for DlpEntryOfNewProfile {
        fn from(value: DlpNewWordListEntry) -> Self {
            Self::WordListEntry(value)
        }
    }

    ///Computed entry field for a profile that an entry is shared into.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Computed entry field for a profile that an entry is
    /// shared into.",
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpEntryProfile {
        pub id: ::uuid::Uuid,
        pub name: ::std::string::String,
    }

    impl DlpEntryProfile {
        pub fn builder() -> crate::dlp::builder::DlpEntryProfile {
            Default::default()
        }
    }

    ///`DlpEntryUpdate`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dlp_EntryUpdateType"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "enabled"
    ///      ],
    ///      "properties": {
    ///        "enabled": {
    ///          "type": "boolean"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DlpEntryUpdate {
        Variant0 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            description: ::std::option::Option<::std::string::String>,
            enabled: bool,
            name: ::std::string::String,
            pattern: DlpPattern,
            #[serde(rename = "type")]
            type_: DlpEntryUpdateVariant0Type,
        },
        Variant1 {
            enabled: bool,
            #[serde(rename = "type")]
            type_: DlpEntryUpdateVariant1Type,
        },
        Variant2 {
            enabled: bool,
            #[serde(rename = "type")]
            type_: DlpEntryUpdateVariant2Type,
        },
    }

    ///`DlpEntryUpdateType`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_CustomEntryUpdateType"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "custom"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "predefined"
    ///          ]
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "integration"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DlpEntryUpdateType {
        Variant0 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            description: ::std::option::Option<::std::string::String>,
            name: ::std::string::String,
            pattern: DlpPattern,
            #[serde(rename = "type")]
            type_: DlpEntryUpdateTypeVariant0Type,
        },
        Variant1 {
            #[serde(rename = "type")]
            type_: DlpEntryUpdateTypeVariant1Type,
        },
        Variant2 {
            #[serde(rename = "type")]
            type_: DlpEntryUpdateTypeVariant2Type,
        },
    }

    ///`DlpEntryWithSharedProfiles`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dlp_EntryWithUploadStatus"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "profiles"
    ///      ],
    ///      "properties": {
    ///        "profiles": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/dlp_EntryProfile"
    ///          },
    ///          "x-stainless-terraform-configurability": "computed_optional"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DlpEntryWithSharedProfiles {
        Variant0 {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            description: ::std::option::Option<::std::string::String>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            pattern: DlpPattern,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            profiles: ::std::vec::Vec<DlpEntryProfile>,
            #[serde(rename = "type")]
            type_: DlpEntryWithSharedProfilesVariant0Type,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
        },
        Variant1 {
            confidence: DlpEntryConfidence,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            profiles: ::std::vec::Vec<DlpEntryProfile>,
            #[serde(rename = "type")]
            type_: DlpEntryWithSharedProfilesVariant1Type,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            variant: ::std::option::Option<DlpPredefinedEntryVariant>,
        },
        Variant2 {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            profiles: ::std::vec::Vec<DlpEntryProfile>,
            #[serde(rename = "type")]
            type_: DlpEntryWithSharedProfilesVariant2Type,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
        },
        Variant3 {
            ///Only applies to custom word lists.
            ///Determines if the words should be matched in a case-sensitive
            /// manner Cannot be set to false if secret is true
            case_sensitive: bool,
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            profiles: ::std::vec::Vec<DlpEntryProfile>,
            secret: bool,
            #[serde(rename = "type")]
            type_: DlpEntryWithSharedProfilesVariant3Type,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
        },
        Variant4 {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            profiles: ::std::vec::Vec<DlpEntryProfile>,
            #[serde(rename = "type")]
            type_: DlpEntryWithSharedProfilesVariant4Type,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
        },
        Variant5 {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            profiles: ::std::vec::Vec<DlpEntryProfile>,
            #[serde(rename = "type")]
            type_: DlpEntryWithSharedProfilesVariant5Type,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
            word_list: ::serde_json::Value,
        },
    }

    ///`DlpEntryWithUploadStatus`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dlp_Entry"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "upload_status": {
    ///          "allOf": [
    ///            {
    ///              "$ref": "#/components/schemas/dlp_DatasetUploadStatus"
    ///            }
    ///          ],
    ///          "x-stainless-terraform-configurability": "computed_optional"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DlpEntryWithUploadStatus {
        Variant0 {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            description: ::std::option::Option<::std::string::String>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            pattern: DlpPattern,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            #[serde(rename = "type")]
            type_: DlpEntryWithUploadStatusVariant0Type,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
        },
        Variant1 {
            confidence: DlpEntryConfidence,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            #[serde(rename = "type")]
            type_: DlpEntryWithUploadStatusVariant1Type,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            variant: ::std::option::Option<DlpPredefinedEntryVariant>,
        },
        Variant2 {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            #[serde(rename = "type")]
            type_: DlpEntryWithUploadStatusVariant2Type,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
        },
        Variant3 {
            ///Only applies to custom word lists.
            ///Determines if the words should be matched in a case-sensitive
            /// manner Cannot be set to false if secret is true
            case_sensitive: bool,
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            secret: bool,
            #[serde(rename = "type")]
            type_: DlpEntryWithUploadStatusVariant3Type,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
        },
        Variant4 {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(rename = "type")]
            type_: DlpEntryWithUploadStatusVariant4Type,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
        },
        Variant5 {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            enabled: bool,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            profile_id: ::std::option::Option<::uuid::Uuid>,
            #[serde(rename = "type")]
            type_: DlpEntryWithUploadStatusVariant5Type,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            upload_status: ::std::option::Option<DlpDatasetUploadStatus>,
            word_list: ::serde_json::Value,
        },
    }

    ///`DlpExactDataEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "case_sensitive",
    ///    "created_at",
    ///    "enabled",
    ///    "id",
    ///    "name",
    ///    "secret",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "case_sensitive": {
    ///      "description": "Only applies to custom word lists.\nDetermines if
    /// the words should be matched in a case-sensitive manner\nCannot be set to
    /// false if secret is true",
    ///      "type": "boolean"
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "secret": {
    ///      "type": "boolean"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpExactDataEntry {
        ///Only applies to custom word lists.
        ///Determines if the words should be matched in a case-sensitive manner
        ///Cannot be set to false if secret is true
        pub case_sensitive: bool,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub enabled: bool,
        pub id: ::uuid::Uuid,
        pub name: ::std::string::String,
        pub secret: bool,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl DlpExactDataEntry {
        pub fn builder() -> crate::dlp::builder::DlpExactDataEntry {
            Default::default()
        }
    }

    ///`DlpIntegrationEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "enabled",
    ///    "id",
    ///    "name",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "profile_id": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "format": "uuid",
    ///      "x-stainless-terraform-configurability": "computed_optional"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpIntegrationEntry {
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub enabled: bool,
        pub id: ::uuid::Uuid,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub profile_id: ::std::option::Option<::uuid::Uuid>,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl DlpIntegrationEntry {
        pub fn builder() -> crate::dlp::builder::DlpIntegrationEntry {
            Default::default()
        }
    }

    ///`DlpIntegrationProfile`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "entries",
    ///    "id",
    ///    "name",
    ///    "shared_entries",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "description": "The description of the profile.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "entries": {
    ///      "deprecated": true,
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_Entry"
    ///      }
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "shared_entries": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_Entry"
    ///      },
    ///      "x-stainless-terraform-configurability": "computed"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpIntegrationProfile {
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///The description of the profile.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub entries: ::std::vec::Vec<DlpEntry>,
        pub id: ::uuid::Uuid,
        pub name: ::std::string::String,
        pub shared_entries: ::std::vec::Vec<DlpEntry>,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl DlpIntegrationProfile {
        pub fn builder() -> crate::dlp::builder::DlpIntegrationProfile {
            Default::default()
        }
    }

    ///`DlpLimits`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "max_dataset_cells"
    ///  ],
    ///  "properties": {
    ///    "max_dataset_cells": {
    ///      "type": "integer",
    ///      "format": "int64",
    ///      "minimum": 0.0
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpLimits {
        pub max_dataset_cells: i64,
    }

    impl DlpLimits {
        pub fn builder() -> crate::dlp::builder::DlpLimits {
            Default::default()
        }
    }

    ///`DlpMessages`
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
    pub struct DlpMessages(pub ::std::vec::Vec<DlpMessagesItem>);

    impl ::std::ops::Deref for DlpMessages {
        type Target = ::std::vec::Vec<DlpMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<DlpMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<DlpMessages> for ::std::vec::Vec<DlpMessagesItem> {
        fn from(value: DlpMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DlpMessagesItem>> for DlpMessages {
        fn from(value: ::std::vec::Vec<DlpMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`DlpMessagesItem`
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
    ///    "documentation_url": {
    ///      "type": "string"
    ///    },
    ///    "message": {
    ///      "type": "string"
    ///    },
    ///    "source": {
    ///      "type": "object",
    ///      "properties": {
    ///        "pointer": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<DlpMessagesItemSource>,
    }

    impl DlpMessagesItem {
        pub fn builder() -> crate::dlp::builder::DlpMessagesItem {
            Default::default()
        }
    }

    ///`DlpMessagesItemSource`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "pointer": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DlpMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl DlpMessagesItemSource {
        pub fn builder() -> crate::dlp::builder::DlpMessagesItemSource {
            Default::default()
        }
    }

    ///`DlpNewCustomEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "name",
    ///    "pattern"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "pattern": {
    ///      "$ref": "#/components/schemas/dlp_Pattern"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpNewCustomEntry {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub enabled: bool,
        pub name: ::std::string::String,
        pub pattern: DlpPattern,
    }

    impl DlpNewCustomEntry {
        pub fn builder() -> crate::dlp::builder::DlpNewCustomEntry {
            Default::default()
        }
    }

    ///`DlpNewCustomEntryWithId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dlp_NewCustomEntry"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "entry_id"
    ///      ],
    ///      "properties": {
    ///        "entry_id": {
    ///          "type": "string",
    ///          "format": "uuid"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpNewCustomEntryWithId {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub enabled: bool,
        pub entry_id: ::uuid::Uuid,
        pub name: ::std::string::String,
        pub pattern: DlpPattern,
    }

    impl DlpNewCustomEntryWithId {
        pub fn builder() -> crate::dlp::builder::DlpNewCustomEntryWithId {
            Default::default()
        }
    }

    ///`DlpNewCustomProfile`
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
    ///    "ai_context_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "allowed_match_count": {
    ///      "description": "Related DLP policies will trigger when the match
    /// count exceeds the number set.",
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "maximum": 1000.0,
    ///      "minimum": 0.0
    ///    },
    ///    "confidence_threshold": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "context_awareness": {
    ///      "$ref": "#/components/schemas/dlp_ContextAwareness"
    ///    },
    ///    "description": {
    ///      "description": "The description of the profile.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "entries": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_EntryOfNewProfile"
    ///      },
    ///      "x-stainless-skip": [
    ///        "terraform"
    ///      ]
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "ocr_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "shared_entries": {
    ///      "description": "Entries from other profiles (e.g. pre-defined
    /// Cloudflare profiles, or your Microsoft Information Protection
    /// profiles).",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_NewSharedEntry"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpNewCustomProfile {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_context_enabled: ::std::option::Option<bool>,
        ///Related DLP policies will trigger when the match count exceeds the
        /// number set.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allowed_match_count: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub confidence_threshold: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub context_awareness: ::std::option::Option<DlpContextAwareness>,
        ///The description of the profile.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub entries: ::std::vec::Vec<DlpEntryOfNewProfile>,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ocr_enabled: ::std::option::Option<bool>,
        ///Entries from other profiles (e.g. pre-defined Cloudflare profiles,
        /// or your Microsoft Information Protection profiles).
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub shared_entries: ::std::vec::Vec<DlpNewSharedEntry>,
    }

    impl DlpNewCustomProfile {
        pub fn builder() -> crate::dlp::builder::DlpNewCustomProfile {
            Default::default()
        }
    }

    ///`DlpNewDataset`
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
    ///    "case_sensitive": {
    ///      "description": "Only applies to custom word lists.\nDetermines if
    /// the words should be matched in a case-sensitive manner\nCannot be set to
    /// false if `secret` is true or undefined",
    ///      "type": "boolean"
    ///    },
    ///    "description": {
    ///      "description": "The description of the dataset.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "encoding_version": {
    ///      "description": "Dataset encoding version\n\nNon-secret custom word
    /// lists with no header are always version 1.\nSecret EDM lists with no
    /// header are version 1.\nMulticolumn CSV with headers are version
    /// 2.\nOmitting this field provides the default value 0, which is
    /// interpreted\nthe same as 1.",
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "secret": {
    ///      "description": "Generate a secret dataset.\n\nIf true, the response
    /// will include a secret to use with the EDM encoder.\nIf false, the
    /// response has no secret and the dataset is uploaded in plaintext.",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpNewDataset {
        ///Only applies to custom word lists.
        ///Determines if the words should be matched in a case-sensitive manner
        ///Cannot be set to false if `secret` is true or undefined
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub case_sensitive: ::std::option::Option<bool>,
        ///The description of the dataset.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Dataset encoding version
        ///
        ///Non-secret custom word lists with no header are always version 1.
        ///Secret EDM lists with no header are version 1.
        ///Multicolumn CSV with headers are version 2.
        ///Omitting this field provides the default value 0, which is
        /// interpreted the same as 1.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub encoding_version: ::std::option::Option<i32>,
        pub name: ::std::string::String,
        ///Generate a secret dataset.
        ///
        ///If true, the response will include a secret to use with the EDM
        /// encoder. If false, the response has no secret and the
        /// dataset is uploaded in plaintext.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub secret: ::std::option::Option<bool>,
    }

    impl DlpNewDataset {
        pub fn builder() -> crate::dlp::builder::DlpNewDataset {
            Default::default()
        }
    }

    ///`DlpNewDatasetColumn`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "oneOf": [
    ///        {
    ///          "title": "Existing Column",
    ///          "type": "object",
    ///          "required": [
    ///            "entry_id"
    ///          ],
    ///          "properties": {
    ///            "entry_id": {
    ///              "type": "string",
    ///              "format": "uuid"
    ///            }
    ///          }
    ///        },
    ///        {
    ///          "title": "New Column",
    ///          "type": "object",
    ///          "required": [
    ///            "entry_name"
    ///          ],
    ///          "properties": {
    ///            "entry_name": {
    ///              "type": "string"
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "header_name",
    ///        "num_cells"
    ///      ],
    ///      "properties": {
    ///        "header_name": {
    ///          "type": "string"
    ///        },
    ///        "num_cells": {
    ///          "type": "integer",
    ///          "format": "int64"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DlpNewDatasetColumn {
        Variant0 {
            entry_id: ::uuid::Uuid,
            header_name: ::std::string::String,
            num_cells: i64,
        },
        Variant1 {
            entry_name: ::std::string::String,
            header_name: ::std::string::String,
            num_cells: i64,
        },
    }

    ///`DlpNewDocumentFingerprint`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "match_percent",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "match_percent": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpNewDocumentFingerprint {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub match_percent: i32,
        pub name: ::std::string::String,
    }

    impl DlpNewDocumentFingerprint {
        pub fn builder() -> crate::dlp::builder::DlpNewDocumentFingerprint {
            Default::default()
        }
    }

    ///`DlpNewEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "name",
    ///    "pattern"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "pattern": {
    ///      "$ref": "#/components/schemas/dlp_Pattern"
    ///    },
    ///    "profile_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpNewEntry {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        pub enabled: bool,
        pub name: ::std::string::String,
        pub pattern: DlpPattern,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub profile_id: ::std::option::Option<::uuid::Uuid>,
    }

    impl DlpNewEntry {
        pub fn builder() -> crate::dlp::builder::DlpNewEntry {
            Default::default()
        }
    }

    ///Used to create a new predefined or integration entry.
    ///
    ///Predefined or integration entries can not be updated via the API so
    ///these fields will update the entry's settings.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Used to create a new predefined or integration
    /// entry.\n\nPredefined or integration entries can not be updated via the
    /// API so\nthese fields will update the entry's settings.",
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "entry_id"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "entry_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "profile_id": {
    ///      "description": "This field is not used as the owning profile.\nFor
    /// predefined entries it is already set to a predefined profile.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpNewPredefinedEntry {
        pub enabled: bool,
        pub entry_id: ::uuid::Uuid,
        ///This field is not used as the owning profile.
        ///For predefined entries it is already set to a predefined profile.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub profile_id: ::std::option::Option<::uuid::Uuid>,
    }

    impl DlpNewPredefinedEntry {
        pub fn builder() -> crate::dlp::builder::DlpNewPredefinedEntry {
            Default::default()
        }
    }

    ///`DlpNewPredefinedProfile`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dlp_PredefinedProfileUpdate"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "profile_id"
    ///      ],
    ///      "properties": {
    ///        "profile_id": {
    ///          "type": "string",
    ///          "format": "uuid"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpNewPredefinedProfile {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_context_enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allowed_match_count: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub confidence_threshold: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub context_awareness: ::std::option::Option<DlpContextAwareness>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub entries: ::std::vec::Vec<DlpPredefinedProfileEntryUpdate>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ocr_enabled: ::std::option::Option<bool>,
        pub profile_id: ::uuid::Uuid,
    }

    impl DlpNewPredefinedProfile {
        pub fn builder() -> crate::dlp::builder::DlpNewPredefinedProfile {
            Default::default()
        }
    }

    ///`DlpNewSharedEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "entry_id"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "entry_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpNewSharedEntry {
        pub enabled: bool,
        pub entry_id: ::uuid::Uuid,
    }

    impl DlpNewSharedEntry {
        pub fn builder() -> crate::dlp::builder::DlpNewSharedEntry {
            Default::default()
        }
    }

    ///`DlpNewWordListEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "name",
    ///    "words"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "words": {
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
    pub struct DlpNewWordListEntry {
        pub enabled: bool,
        pub name: ::std::string::String,
        pub words: ::std::vec::Vec<::std::string::String>,
    }

    impl DlpNewWordListEntry {
        pub fn builder() -> crate::dlp::builder::DlpNewWordListEntry {
            Default::default()
        }
    }

    ///`DlpPattern`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "regex"
    ///  ],
    ///  "properties": {
    ///    "regex": {
    ///      "type": "string"
    ///    },
    ///    "validation": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_Validation"
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpPattern {
        pub regex: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation: ::std::option::Option<DlpValidation>,
    }

    impl DlpPattern {
        pub fn builder() -> crate::dlp::builder::DlpPattern {
            Default::default()
        }
    }

    ///`DlpPayloadLogSetting`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "masking_level",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "masking_level": {
    ///      "$ref": "#/components/schemas/dlp_PayloadLogMaskingLevel"
    ///    },
    ///    "public_key": {
    ///      "description": "Base64-encoded public key for encrypting payload
    /// logs. Null when payload logging is disabled.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpPayloadLogSetting {
        pub masking_level: DlpPayloadLogMaskingLevel,
        ///Base64-encoded public key for encrypting payload logs. Null when
        /// payload logging is disabled.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub public_key: ::std::option::Option<::std::string::String>,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl DlpPayloadLogSetting {
        pub fn builder() -> crate::dlp::builder::DlpPayloadLogSetting {
            Default::default()
        }
    }

    ///Request model for updating payload log settings - supports partial
    /// updates.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Request model for updating payload log settings -
    /// supports partial updates.",
    ///  "type": "object",
    ///  "properties": {
    ///    "masking_level": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_PayloadLogMaskingLevel"
    ///        }
    ///      ]
    ///    },
    ///    "public_key": {
    ///      "description": "Base64-encoded public key for encrypting payload
    /// logs.\n\n- Set to null or empty string to disable payload logging.\n-
    /// Set to a non-empty base64 string to enable payload logging with the
    /// given key.\n\nFor customers with configurable payload masking feature
    /// rolled out:\n- If the field is missing, the existing setting will be
    /// kept. Note that this is different from setting to null or empty
    /// string.\n\nFor all other customers:\n- If the field is missing, the
    /// existing setting will be cleared.",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpPayloadLogSettingUpdate {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub masking_level: ::std::option::Option<DlpPayloadLogMaskingLevel>,
        ///Base64-encoded public key for encrypting payload logs.
        ///
        /// - Set to null or empty string to disable payload logging.
        /// - Set to a non-empty base64 string to enable payload logging with
        ///   the given key.
        ///
        ///For customers with configurable payload masking feature rolled out:
        /// - If the field is missing, the existing setting will be kept. Note
        ///   that this is different from setting to null or empty string.
        ///
        ///For all other customers:
        /// - If the field is missing, the existing setting will be cleared.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub public_key: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DlpPayloadLogSettingUpdate {
        fn default() -> Self {
            Self {
                masking_level: Default::default(),
                public_key: Default::default(),
            }
        }
    }

    impl DlpPayloadLogSettingUpdate {
        pub fn builder() -> crate::dlp::builder::DlpPayloadLogSettingUpdate {
            Default::default()
        }
    }

    ///`DlpPredefinedEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "confidence",
    ///    "enabled",
    ///    "id",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "confidence": {
    ///      "$ref": "#/components/schemas/dlp_EntryConfidence"
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "profile_id": {
    ///      "deprecated": true,
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "format": "uuid"
    ///    },
    ///    "variant": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_PredefinedEntryVariant"
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpPredefinedEntry {
        pub confidence: DlpEntryConfidence,
        pub enabled: bool,
        pub id: ::uuid::Uuid,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub profile_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub variant: ::std::option::Option<DlpPredefinedEntryVariant>,
    }

    impl DlpPredefinedEntry {
        pub fn builder() -> crate::dlp::builder::DlpPredefinedEntry {
            Default::default()
        }
    }

    ///`DlpPredefinedEntryUpdate`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enabled"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpPredefinedEntryUpdate {
        pub enabled: bool,
    }

    impl DlpPredefinedEntryUpdate {
        pub fn builder() -> crate::dlp::builder::DlpPredefinedEntryUpdate {
            Default::default()
        }
    }

    ///`DlpPredefinedEntryVariant`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "topic_type",
    ///        "type"
    ///      ],
    ///      "properties": {
    ///        "description": {
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ]
    ///        },
    ///        "topic_type": {
    ///          "$ref": "#/components/schemas/dlp_PromptTopicType"
    ///        },
    ///        "type": {
    ///          "type": "string",
    ///          "enum": [
    ///            "PromptTopic"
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
    pub enum DlpPredefinedEntryVariant {
        PromptTopic {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            description: ::std::option::Option<::std::string::String>,
            topic_type: DlpPromptTopicType,
        },
    }

    ///`DlpPredefinedProfile`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "allowed_match_count",
    ///    "entries",
    ///    "id",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "ai_context_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "allowed_match_count": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "confidence_threshold": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_Confidence"
    ///        }
    ///      ]
    ///    },
    ///    "context_awareness": {
    ///      "$ref": "#/components/schemas/dlp_ContextAwareness"
    ///    },
    ///    "entries": {
    ///      "deprecated": true,
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_Entry"
    ///      }
    ///    },
    ///    "id": {
    ///      "description": "The id of the predefined profile (uuid).",
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "description": "The name of the predefined profile.",
    ///      "type": "string"
    ///    },
    ///    "ocr_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "open_access": {
    ///      "description": "Whether this profile can be accessed by anyone.",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpPredefinedProfile {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_context_enabled: ::std::option::Option<bool>,
        pub allowed_match_count: i32,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub confidence_threshold: ::std::option::Option<DlpConfidence>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub context_awareness: ::std::option::Option<DlpContextAwareness>,
        pub entries: ::std::vec::Vec<DlpEntry>,
        ///The id of the predefined profile (uuid).
        pub id: ::uuid::Uuid,
        ///The name of the predefined profile.
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ocr_enabled: ::std::option::Option<bool>,
        ///Whether this profile can be accessed by anyone.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub open_access: ::std::option::Option<bool>,
    }

    impl DlpPredefinedProfile {
        pub fn builder() -> crate::dlp::builder::DlpPredefinedProfile {
            Default::default()
        }
    }

    ///`DlpPredefinedProfileConfig`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "allowed_match_count",
    ///    "confidence_threshold",
    ///    "enabled_entries",
    ///    "entries",
    ///    "id",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "ai_context_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "allowed_match_count": {
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "confidence_threshold": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "enabled_entries": {
    ///      "description": "Entries to enable for this predefined profile. Any
    /// entries not provided will be disabled.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "entries": {
    ///      "description": "This field has been deprecated for
    /// `enabled_entries`.",
    ///      "deprecated": true,
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_Entry"
    ///      }
    ///    },
    ///    "id": {
    ///      "description": "The id of the predefined profile (uuid).",
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "description": "The name of the predefined profile.",
    ///      "type": "string"
    ///    },
    ///    "ocr_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "open_access": {
    ///      "description": "Whether this profile can be accessed by anyone.",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpPredefinedProfileConfig {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_context_enabled: ::std::option::Option<bool>,
        pub allowed_match_count: i32,
        pub confidence_threshold: ::std::option::Option<::std::string::String>,
        ///Entries to enable for this predefined profile. Any entries not
        /// provided will be disabled.
        pub enabled_entries: ::std::vec::Vec<::uuid::Uuid>,
        ///This field has been deprecated for `enabled_entries`.
        pub entries: ::std::vec::Vec<DlpEntry>,
        ///The id of the predefined profile (uuid).
        pub id: ::uuid::Uuid,
        ///The name of the predefined profile.
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ocr_enabled: ::std::option::Option<bool>,
        ///Whether this profile can be accessed by anyone.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub open_access: ::std::option::Option<bool>,
    }

    impl DlpPredefinedProfileConfig {
        pub fn builder() -> crate::dlp::builder::DlpPredefinedProfileConfig {
            Default::default()
        }
    }

    ///`DlpPredefinedProfileConfigUpdate`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "ai_context_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "allowed_match_count": {
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "format": "int32",
    ///      "maximum": 1000.0,
    ///      "minimum": 0.0
    ///    },
    ///    "confidence_threshold": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "enabled_entries": {
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "entries": {
    ///      "deprecated": true,
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_PredefinedProfileEntryUpdate"
    ///      },
    ///      "x-stainless-terraform-configurability": "computed_optional"
    ///    },
    ///    "ocr_enabled": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpPredefinedProfileConfigUpdate {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_context_enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allowed_match_count: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub confidence_threshold: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled_entries: ::std::option::Option<::std::vec::Vec<::uuid::Uuid>>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub entries: ::std::vec::Vec<DlpPredefinedProfileEntryUpdate>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ocr_enabled: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for DlpPredefinedProfileConfigUpdate {
        fn default() -> Self {
            Self {
                ai_context_enabled: Default::default(),
                allowed_match_count: Default::default(),
                confidence_threshold: Default::default(),
                enabled_entries: Default::default(),
                entries: Default::default(),
                ocr_enabled: Default::default(),
            }
        }
    }

    impl DlpPredefinedProfileConfigUpdate {
        pub fn builder() -> crate::dlp::builder::DlpPredefinedProfileConfigUpdate {
            Default::default()
        }
    }

    ///`DlpPredefinedProfileEntryUpdate`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpPredefinedProfileEntryUpdate {
        pub enabled: bool,
        pub id: ::uuid::Uuid,
    }

    impl DlpPredefinedProfileEntryUpdate {
        pub fn builder() -> crate::dlp::builder::DlpPredefinedProfileEntryUpdate {
            Default::default()
        }
    }

    ///`DlpPredefinedProfileUpdate`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "ai_context_enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "allowed_match_count": {
    ///      "examples": [
    ///        5
    ///      ],
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "format": "int32",
    ///      "maximum": 1000.0,
    ///      "minimum": 0.0
    ///    },
    ///    "confidence_threshold": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "context_awareness": {
    ///      "$ref": "#/components/schemas/dlp_ContextAwareness"
    ///    },
    ///    "entries": {
    ///      "deprecated": true,
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_PredefinedProfileEntryUpdate"
    ///      }
    ///    },
    ///    "ocr_enabled": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpPredefinedProfileUpdate {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ai_context_enabled: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub allowed_match_count: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub confidence_threshold: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub context_awareness: ::std::option::Option<DlpContextAwareness>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub entries: ::std::vec::Vec<DlpPredefinedProfileEntryUpdate>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ocr_enabled: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for DlpPredefinedProfileUpdate {
        fn default() -> Self {
            Self {
                ai_context_enabled: Default::default(),
                allowed_match_count: Default::default(),
                confidence_threshold: Default::default(),
                context_awareness: Default::default(),
                entries: Default::default(),
                ocr_enabled: Default::default(),
            }
        }
    }

    impl DlpPredefinedProfileUpdate {
        pub fn builder() -> crate::dlp::builder::DlpPredefinedProfileUpdate {
            Default::default()
        }
    }

    ///`DlpProfile`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "title": "Custom Profile",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_CustomProfile"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "custom"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Predefined Profile",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_PredefinedProfile"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "predefined"
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "title": "Integration Profile",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_IntegrationProfile"
    ///        },
    ///        {
    ///          "type": "object",
    ///          "required": [
    ///            "type"
    ///          ],
    ///          "properties": {
    ///            "type": {
    ///              "type": "string",
    ///              "enum": [
    ///                "integration"
    ///              ]
    ///            }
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
    pub enum DlpProfile {
        CustomProfile {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ai_context_enabled: ::std::option::Option<bool>,
            ///Related DLP policies will trigger when the match count exceeds
            /// the number set.
            allowed_match_count: i32,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            confidence_threshold: ::std::option::Option<DlpConfidence>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            context_awareness: ::std::option::Option<DlpContextAwareness>,
            ///When the profile was created.
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            ///The description of the profile.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            description: ::std::option::Option<::std::string::String>,
            #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
            entries: ::std::vec::Vec<DlpEntry>,
            ///The id of the profile (uuid).
            id: ::uuid::Uuid,
            ///The name of the profile.
            name: ::std::string::String,
            ocr_enabled: bool,
            #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
            shared_entries: ::std::vec::Vec<DlpEntry>,
            #[serde(rename = "type")]
            type_: CustomProfileType,
            ///When the profile was lasted updated.
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        },
        PredefinedProfile {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ai_context_enabled: ::std::option::Option<bool>,
            allowed_match_count: i32,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            confidence_threshold: ::std::option::Option<DlpConfidence>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            context_awareness: ::std::option::Option<DlpContextAwareness>,
            entries: ::std::vec::Vec<DlpEntry>,
            ///The id of the predefined profile (uuid).
            id: ::uuid::Uuid,
            ///The name of the predefined profile.
            name: ::std::string::String,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            ocr_enabled: ::std::option::Option<bool>,
            ///Whether this profile can be accessed by anyone.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            open_access: ::std::option::Option<bool>,
            #[serde(rename = "type")]
            type_: PredefinedProfileType,
        },
        IntegrationProfile {
            created_at: ::chrono::DateTime<::chrono::offset::Utc>,
            ///The description of the profile.
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            description: ::std::option::Option<::std::string::String>,
            entries: ::std::vec::Vec<DlpEntry>,
            id: ::uuid::Uuid,
            name: ::std::string::String,
            shared_entries: ::std::vec::Vec<DlpEntry>,
            #[serde(rename = "type")]
            type_: IntegrationProfileType,
            updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        },
    }

    ///`DlpProfileArray`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/dlp_Profile"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DlpProfileArray(pub ::std::vec::Vec<DlpProfile>);

    impl ::std::ops::Deref for DlpProfileArray {
        type Target = ::std::vec::Vec<DlpProfile>;
        fn deref(&self) -> &::std::vec::Vec<DlpProfile> {
            &self.0
        }
    }

    impl ::std::convert::From<DlpProfileArray> for ::std::vec::Vec<DlpProfile> {
        fn from(value: DlpProfileArray) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DlpProfile>> for DlpProfileArray {
        fn from(value: ::std::vec::Vec<DlpProfile>) -> Self {
            Self(value)
        }
    }

    ///`DlpProfileEntryUpdate`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/dlp_NewCustomEntryWithId"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/dlp_NewCustomEntry"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum DlpProfileEntryUpdate {
        Variant0(DlpNewCustomEntryWithId),
        Variant1(DlpNewCustomEntry),
    }

    impl ::std::convert::From<DlpNewCustomEntryWithId> for DlpProfileEntryUpdate {
        fn from(value: DlpNewCustomEntryWithId) -> Self {
            Self::Variant0(value)
        }
    }

    impl ::std::convert::From<DlpNewCustomEntry> for DlpProfileEntryUpdate {
        fn from(value: DlpNewCustomEntry) -> Self {
            Self::Variant1(value)
        }
    }

    ///`DlpRegexValidationQuery`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "regex"
    ///  ],
    ///  "properties": {
    ///    "max_match_bytes": {
    ///      "description": "Maximum number of bytes that the regular expression
    /// can match.\n\nIf this is `null` then there is no limit on the length.
    /// Patterns can use\n`*` and `+`. Otherwise repeats should use a range
    /// `{m,n}` to restrict\npatterns to the length. If this field is missing,
    /// then a default length\nlimit is used.\n\nNote that the length is
    /// specified in bytes. Since regular expressions\nuse UTF-8 the pattern `.`
    /// can match up to 4 bytes. Hence `.{1,256}`\nhas a maximum length of 1024
    /// bytes.",
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "format": "int32",
    ///      "minimum": 0.0
    ///    },
    ///    "regex": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpRegexValidationQuery {
        ///Maximum number of bytes that the regular expression can match.
        ///
        ///If this is `null` then there is no limit on the length. Patterns can
        /// use `*` and `+`. Otherwise repeats should use a range
        /// `{m,n}` to restrict patterns to the length. If this field is
        /// missing, then a default length limit is used.
        ///
        ///Note that the length is specified in bytes. Since regular
        /// expressions use UTF-8 the pattern `.` can match up to 4
        /// bytes. Hence `.{1,256}` has a maximum length of 1024 bytes.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub max_match_bytes: ::std::option::Option<i32>,
        pub regex: ::std::string::String,
    }

    impl DlpRegexValidationQuery {
        pub fn builder() -> crate::dlp::builder::DlpRegexValidationQuery {
            Default::default()
        }
    }

    ///`DlpRegexValidationResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "valid"
    ///  ],
    ///  "properties": {
    ///    "valid": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpRegexValidationResult {
        pub valid: bool,
    }

    impl DlpRegexValidationResult {
        pub fn builder() -> crate::dlp::builder::DlpRegexValidationResult {
            Default::default()
        }
    }

    ///`DlpRiskEvent`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "name",
    ///    "risk_level",
    ///    "timestamp"
    ///  ],
    ///  "properties": {
    ///    "event_details": {},
    ///    "id": {
    ///      "type": "string"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "risk_level": {
    ///      "$ref": "#/components/schemas/dlp_RiskLevel"
    ///    },
    ///    "timestamp": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpRiskEvent {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub event_details: ::std::option::Option<::serde_json::Value>,
        pub id: ::std::string::String,
        pub name: ::std::string::String,
        pub risk_level: DlpRiskLevel,
        pub timestamp: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl DlpRiskEvent {
        pub fn builder() -> crate::dlp::builder::DlpRiskEvent {
            Default::default()
        }
    }

    ///`DlpRiskEvents`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "email",
    ///    "events",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "email": {
    ///      "type": "string"
    ///    },
    ///    "events": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_RiskEvent"
    ///      }
    ///    },
    ///    "last_reset_time": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "format": "date-time"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "risk_level": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/dlp_RiskLevel"
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpRiskEvents {
        pub email: ::std::string::String,
        pub events: ::std::vec::Vec<DlpRiskEvent>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub last_reset_time: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub risk_level: ::std::option::Option<DlpRiskLevel>,
    }

    impl DlpRiskEvents {
        pub fn builder() -> crate::dlp::builder::DlpRiskEvents {
            Default::default()
        }
    }

    ///`DlpRiskScoreIntegration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "account_tag",
    ///    "active",
    ///    "created_at",
    ///    "id",
    ///    "integration_type",
    ///    "reference_id",
    ///    "tenant_url",
    ///    "well_known_url"
    ///  ],
    ///  "properties": {
    ///    "account_tag": {
    ///      "description": "The Cloudflare account tag.",
    ///      "type": "string"
    ///    },
    ///    "active": {
    ///      "description": "Whether this integration is enabled and should
    /// export changes in risk score.",
    ///      "type": "boolean"
    ///    },
    ///    "created_at": {
    ///      "description": "When the integration was created in RFC3339
    /// format.",
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "id": {
    ///      "description": "The id of the integration, a UUIDv4.",
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "integration_type": {
    ///      "$ref": "#/components/schemas/dlp_RiskScoreIntegrationType"
    ///    },
    ///    "reference_id": {
    ///      "description": "A reference ID defined by the client.\nShould be
    /// set to the Access-Okta IDP integration ID.\nUseful when the risk-score
    /// integration needs to be associated with a secondary asset and recalled
    /// using that ID.",
    ///      "type": "string"
    ///    },
    ///    "tenant_url": {
    ///      "description": "The base URL for the tenant. E.g. \"https://tenant.okta.com\".",
    ///      "type": "string"
    ///    },
    ///    "well_known_url": {
    ///      "description": "The URL for the Shared Signals Framework configuration, e.g. \"/.well-known/sse-configuration/{integration_uuid}/\". https://openid.net/specs/openid-sse-framework-1_0.html#rfc.section.6.2.1.",
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpRiskScoreIntegration {
        ///The Cloudflare account tag.
        pub account_tag: ::std::string::String,
        ///Whether this integration is enabled and should export changes in
        /// risk score.
        pub active: bool,
        ///When the integration was created in RFC3339 format.
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///The id of the integration, a UUIDv4.
        pub id: ::uuid::Uuid,
        pub integration_type: DlpRiskScoreIntegrationType,
        ///A reference ID defined by the client.
        ///Should be set to the Access-Okta IDP integration ID.
        ///Useful when the risk-score integration needs to be associated with a
        /// secondary asset and recalled using that ID.
        pub reference_id: ::std::string::String,
        ///The base URL for the tenant. E.g. "https://tenant.okta.com".
        pub tenant_url: ::std::string::String,
        ///The URL for the Shared Signals Framework configuration, e.g. "/.well-known/sse-configuration/{integration_uuid}/". https://openid.net/specs/openid-sse-framework-1_0.html#rfc.section.6.2.1.
        pub well_known_url: ::std::string::String,
    }

    impl DlpRiskScoreIntegration {
        pub fn builder() -> crate::dlp::builder::DlpRiskScoreIntegration {
            Default::default()
        }
    }

    ///`DlpRiskScoreIntegrationArray`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/dlp_RiskScoreIntegration"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct DlpRiskScoreIntegrationArray(pub ::std::vec::Vec<DlpRiskScoreIntegration>);

    impl ::std::ops::Deref for DlpRiskScoreIntegrationArray {
        type Target = ::std::vec::Vec<DlpRiskScoreIntegration>;
        fn deref(&self) -> &::std::vec::Vec<DlpRiskScoreIntegration> {
            &self.0
        }
    }

    impl ::std::convert::From<DlpRiskScoreIntegrationArray>
        for ::std::vec::Vec<DlpRiskScoreIntegration>
    {
        fn from(value: DlpRiskScoreIntegrationArray) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<DlpRiskScoreIntegration>>
        for DlpRiskScoreIntegrationArray
    {
        fn from(value: ::std::vec::Vec<DlpRiskScoreIntegration>) -> Self {
            Self(value)
        }
    }

    ///`DlpRiskSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "users"
    ///  ],
    ///  "properties": {
    ///    "users": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/dlp_UserRiskInfo"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpRiskSummary {
        pub users: ::std::vec::Vec<DlpUserRiskInfo>,
    }

    impl DlpRiskSummary {
        pub fn builder() -> crate::dlp::builder::DlpRiskSummary {
            Default::default()
        }
    }

    ///`DlpSharedEntryUpdate`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "entry_id"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "entry_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpSharedEntryUpdate {
        pub enabled: bool,
        pub entry_id: ::uuid::Uuid,
    }

    impl DlpSharedEntryUpdate {
        pub fn builder() -> crate::dlp::builder::DlpSharedEntryUpdate {
            Default::default()
        }
    }

    ///Content types to exclude from context analysis and return all matches.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Content types to exclude from context analysis and
    /// return all matches.",
    ///  "type": "object",
    ///  "required": [
    ///    "files"
    ///  ],
    ///  "properties": {
    ///    "files": {
    ///      "description": "If the content type is a file, skip context
    /// analysis and return all matches.",
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpSkipConfig {
        ///If the content type is a file, skip context analysis and return all
        /// matches.
        pub files: bool,
    }

    impl DlpSkipConfig {
        pub fn builder() -> crate::dlp::builder::DlpSkipConfig {
            Default::default()
        }
    }

    ///`DlpUpdateAddinAccountMapping`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "auth_requirements"
    ///  ],
    ///  "properties": {
    ///    "auth_requirements": {
    ///      "$ref": "#/components/schemas/dlp_AddinAuth"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpUpdateAddinAccountMapping {
        pub auth_requirements: DlpAddinAuth,
    }

    impl DlpUpdateAddinAccountMapping {
        pub fn builder() -> crate::dlp::builder::DlpUpdateAddinAccountMapping {
            Default::default()
        }
    }

    ///`DlpUpdateBehavior`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "enabled",
    ///    "risk_level"
    ///  ],
    ///  "properties": {
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "risk_level": {
    ///      "$ref": "#/components/schemas/dlp_RiskLevel"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpUpdateBehavior {
        pub enabled: bool,
        pub risk_level: DlpRiskLevel,
    }

    impl DlpUpdateBehavior {
        pub fn builder() -> crate::dlp::builder::DlpUpdateBehavior {
            Default::default()
        }
    }

    ///`DlpUpdateBehaviors`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "behaviors"
    ///  ],
    ///  "properties": {
    ///    "behaviors": {
    ///      "type": "object",
    ///      "additionalProperties": {
    ///        "$ref": "#/components/schemas/dlp_UpdateBehavior"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpUpdateBehaviors {
        pub behaviors: ::std::collections::HashMap<::std::string::String, DlpUpdateBehavior>,
    }

    impl DlpUpdateBehaviors {
        pub fn builder() -> crate::dlp::builder::DlpUpdateBehaviors {
            Default::default()
        }
    }

    ///`DlpUpdateDocumentFingerprint`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "description": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "match_percent": {
    ///      "type": [
    ///        "integer",
    ///        "null"
    ///      ],
    ///      "format": "int32"
    ///    },
    ///    "name": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpUpdateDocumentFingerprint {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub match_percent: ::std::option::Option<i32>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for DlpUpdateDocumentFingerprint {
        fn default() -> Self {
            Self {
                description: Default::default(),
                match_percent: Default::default(),
                name: Default::default(),
            }
        }
    }

    impl DlpUpdateDocumentFingerprint {
        pub fn builder() -> crate::dlp::builder::DlpUpdateDocumentFingerprint {
            Default::default()
        }
    }

    ///Used to update multiple email rule priorities as an atomic action,
    ///to support patterns such as swapping the priorities of two email rules.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Used to update multiple email rule priorities as an
    /// atomic action,\nto support patterns such as swapping the priorities of
    /// two email rules.",
    ///  "type": "object",
    ///  "required": [
    ///    "new_priorities"
    ///  ],
    ///  "properties": {
    ///    "new_priorities": {
    ///      "type": "object",
    ///      "additionalProperties": {
    ///        "type": "integer",
    ///        "format": "int32",
    ///        "minimum": 0.0
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpUpdateEmailRulePriorities {
        pub new_priorities: ::std::collections::HashMap<::std::string::String, i32>,
    }

    impl DlpUpdateEmailRulePriorities {
        pub fn builder() -> crate::dlp::builder::DlpUpdateEmailRulePriorities {
            Default::default()
        }
    }

    ///`DlpUpdateIntegrationBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "active",
    ///    "tenant_url"
    ///  ],
    ///  "properties": {
    ///    "active": {
    ///      "description": "Whether this integration is enabled. If disabled,
    /// no risk changes will be exported to the third-party.",
    ///      "type": "boolean"
    ///    },
    ///    "reference_id": {
    ///      "description": "A reference id that can be supplied by the client. Currently this should be set to the Access-Okta IDP ID (a UUIDv4).\nhttps://developers.cloudflare.com/api/operations/access-identity-providers-get-an-access-identity-provider",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ]
    ///    },
    ///    "tenant_url": {
    ///      "description": "The base url of the tenant, e.g. \"https://tenant.okta.com\".",
    ///      "type": "string",
    ///      "format": "uri"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpUpdateIntegrationBody {
        ///Whether this integration is enabled. If disabled, no risk changes
        /// will be exported to the third-party.
        pub active: bool,
        ///A reference id that can be supplied by the client. Currently this
        /// should be set to the Access-Okta IDP ID (a UUIDv4). https://developers.cloudflare.com/api/operations/access-identity-providers-get-an-access-identity-provider
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference_id: ::std::option::Option<::std::string::String>,
        ///The base url of the tenant, e.g. "https://tenant.okta.com".
        pub tenant_url: ::std::string::String,
    }

    impl DlpUpdateIntegrationBody {
        pub fn builder() -> crate::dlp::builder::DlpUpdateIntegrationBody {
            Default::default()
        }
    }

    ///`DlpUserRiskInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "email",
    ///    "event_count",
    ///    "last_event",
    ///    "max_risk_level",
    ///    "name",
    ///    "user_id"
    ///  ],
    ///  "properties": {
    ///    "email": {
    ///      "type": "string"
    ///    },
    ///    "event_count": {
    ///      "type": "integer",
    ///      "minimum": 0.0
    ///    },
    ///    "last_event": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "max_risk_level": {
    ///      "$ref": "#/components/schemas/dlp_RiskLevel"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "user_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpUserRiskInfo {
        pub email: ::std::string::String,
        pub event_count: u64,
        pub last_event: ::chrono::DateTime<::chrono::offset::Utc>,
        pub max_risk_level: DlpRiskLevel,
        pub name: ::std::string::String,
        pub user_id: ::uuid::Uuid,
    }

    impl DlpUserRiskInfo {
        pub fn builder() -> crate::dlp::builder::DlpUserRiskInfo {
            Default::default()
        }
    }

    ///`DlpWordListEntry`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "enabled",
    ///    "id",
    ///    "name",
    ///    "updated_at",
    ///    "word_list"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "enabled": {
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "profile_id": {
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "format": "uuid"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "word_list": {}
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct DlpWordListEntry {
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub enabled: bool,
        pub id: ::uuid::Uuid,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub profile_id: ::std::option::Option<::uuid::Uuid>,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub word_list: ::serde_json::Value,
    }

    impl DlpWordListEntry {
        pub fn builder() -> crate::dlp::builder::DlpWordListEntry {
            Default::default()
        }
    }
