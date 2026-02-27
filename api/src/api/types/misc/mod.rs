use crate::api::types::*;

    ///Move rule to before rule with ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Move rule to before rule with ID.",
    ///  "type": "object",
    ///  "properties": {
    ///    "after": {
    ///      "description": "Move rule to after rule with this ID.",
    ///      "examples": [
    ///        "0d9bf70c-92e1-4bb3-9411-34a3bcc59003"
    ///      ],
    ///      "type": "string",
    ///      "format": "uuid",
    ///      "maxLength": 36,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldAfter {
        ///Move rule to after rule with this ID.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub after: ::std::option::Option<::uuid::Uuid>,
    }

    impl ::std::default::Default for ApiShieldAfter {
        fn default() -> Self {
            Self {
                after: Default::default(),
            }
        }
    }

    impl ApiShieldAfter {
        pub fn builder() -> crate::api::builder::ApiShieldAfter {
            Default::default()
        }
    }

    ///`ApiShieldApiDiscoveryPatchMultipleRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "3818d821-5901-4147-a474-f5f5aec1d54e": {
    ///        "state": "ignored"
    ///      },
    ///      "b17c8043-99a0-4202-b7d9-8f7cdbee02cd": {
    ///        "state": "review"
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "$ref":
    /// "#/components/schemas/
    /// api-shield_api_discovery_patch_multiple_request_entry"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldApiDiscoveryPatchMultipleRequest(
        pub  ::std::collections::HashMap<
            ::std::string::String,
            ApiShieldApiDiscoveryPatchMultipleRequestEntry,
        >,
    );

    impl ::std::ops::Deref for ApiShieldApiDiscoveryPatchMultipleRequest {
        type Target = ::std::collections::HashMap<
            ::std::string::String,
            ApiShieldApiDiscoveryPatchMultipleRequestEntry,
        >;
        fn deref(
            &self,
        ) -> &::std::collections::HashMap<
            ::std::string::String,
            ApiShieldApiDiscoveryPatchMultipleRequestEntry,
        > {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldApiDiscoveryPatchMultipleRequest>
        for ::std::collections::HashMap<
            ::std::string::String,
            ApiShieldApiDiscoveryPatchMultipleRequestEntry,
        >
    {
        fn from(value: ApiShieldApiDiscoveryPatchMultipleRequest) -> Self {
            value.0
        }
    }

    ///Mappings of discovered operations (keys) to objects describing their
    /// state
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Mappings of discovered operations (keys) to objects
    /// describing their state",
    ///  "type": "object",
    ///  "properties": {
    ///    "state": {
    ///      "$ref": "#/components/schemas/api-shield_api_discovery_state_patch"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldApiDiscoveryPatchMultipleRequestEntry {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub state: ::std::option::Option<ApiShieldApiDiscoveryStatePatch>,
    }

    impl ::std::default::Default for ApiShieldApiDiscoveryPatchMultipleRequestEntry {
        fn default() -> Self {
            Self {
                state: Default::default(),
            }
        }
    }

    impl ApiShieldApiDiscoveryPatchMultipleRequestEntry {
        pub fn builder() -> crate::api::builder::ApiShieldApiDiscoveryPatchMultipleRequestEntry {
            Default::default()
        }
    }

    ///`ApiShieldApiPatchDiscoveredOperationBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "state": {
    ///      "allOf": [
    ///        {
    ///          "$ref":
    /// "#/components/schemas/api-shield_api_discovery_state_patch"
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldApiPatchDiscoveredOperationBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub state: ::std::option::Option<ApiShieldApiDiscoveryStatePatch>,
    }

    impl ::std::default::Default for ApiShieldApiPatchDiscoveredOperationBody {
        fn default() -> Self {
            Self {
                state: Default::default(),
            }
        }
    }

    impl ApiShieldApiPatchDiscoveredOperationBody {
        pub fn builder() -> crate::api::builder::ApiShieldApiPatchDiscoveredOperationBody {
            Default::default()
        }
    }

    ///`ApiShieldApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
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
    pub struct ApiShieldApiResponseCollection {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<ApiShieldApiResponseCollectionResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldApiResponseCollection {
        pub fn builder() -> crate::api::builder::ApiShieldApiResponseCollection {
            Default::default()
        }
    }

    ///`ApiShieldApiResponseCollectionResultInfo`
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
    pub struct ApiShieldApiResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for ApiShieldApiResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl ApiShieldApiResponseCollectionResultInfo {
        pub fn builder() -> crate::api::builder::ApiShieldApiResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`ApiShieldApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/api-shield_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/api-shield_messages"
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
    pub struct ApiShieldApiResponseCommon {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldApiResponseCommon {
        pub fn builder() -> crate::api::builder::ApiShieldApiResponseCommon {
            Default::default()
        }
    }

    ///`ApiShieldApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/api-shield_messages"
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
    ///          "$ref": "#/components/schemas/api-shield_messages"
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
    pub struct ApiShieldApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<ApiShieldApiResponseCommonFailureErrorsItem>,
        pub messages: ApiShieldMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldApiResponseCommonFailure {
        pub fn builder() -> crate::api::builder::ApiShieldApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`ApiShieldApiResponseCommonFailureErrorsItem`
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
    pub struct ApiShieldApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<ApiShieldApiResponseCommonFailureErrorsItemSource>,
    }

    impl ApiShieldApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::api::builder::ApiShieldApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`ApiShieldApiResponseCommonFailureErrorsItemSource`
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
    pub struct ApiShieldApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for ApiShieldApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl ApiShieldApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::api::builder::ApiShieldApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`ApiShieldApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldApiResponseSingle(pub ApiShieldApiResponseCommon);

    impl ::std::ops::Deref for ApiShieldApiResponseSingle {
        type Target = ApiShieldApiResponseCommon;
        fn deref(&self) -> &ApiShieldApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldApiResponseSingle> for ApiShieldApiResponseCommon {
        fn from(value: ApiShieldApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<ApiShieldApiResponseCommon> for ApiShieldApiResponseSingle {
        fn from(value: ApiShieldApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`ApiShieldApiResponseSingleObj`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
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
    pub struct ApiShieldApiResponseSingleObj {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub result: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldApiResponseSingleObj {
        pub fn builder() -> crate::api::builder::ApiShieldApiResponseSingleObj {
            Default::default()
        }
    }

    ///Auth ID Characteristic
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Auth ID Characteristic",
    ///  "required": [
    ///    "name",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "name": {
    ///      "description": "The name of the characteristic field, i.e., the
    /// header or cookie name.",
    ///      "examples": [
    ///        "authorization"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 128,
    ///      "x-auditable": true
    ///    },
    ///    "type": {
    ///      "description": "The type of characteristic.",
    ///      "examples": [
    ///        "header"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "header",
    ///        "cookie"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldAuthIdCharacteristic {
        ///The name of the characteristic field, i.e., the header or cookie
        /// name.
        pub name: ApiShieldAuthIdCharacteristicName,
        ///The type of characteristic.
        #[serde(rename = "type")]
        pub type_: ApiShieldAuthIdCharacteristicType,
    }

    impl ApiShieldAuthIdCharacteristic {
        pub fn builder() -> crate::api::builder::ApiShieldAuthIdCharacteristic {
            Default::default()
        }
    }

    ///Auth ID Characteristic extracted from JWT Token Claims
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Auth ID Characteristic extracted from JWT Token
    /// Claims",
    ///  "type": "object",
    ///  "required": [
    ///    "name",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "name": {
    ///      "description": "Claim location expressed as `$(token_config_id):$(json_path)`, where `token_config_id` \nis the ID of the token configuration used in validating the JWT, and `json_path` is a RFC 9535 \nJSONPath (https://goessner.net/articles/JsonPath/, https://www.rfc-editor.org/rfc/rfc9535.html).\nThe JSONPath expression may be in dot or bracket notation, may only specify literal keys\nor array indexes, and must return a singleton value, which will be interpreted as a string.\n",
    ///      "examples": [
    ///        "e0de1a3a-8c2c-4f90-98d8-cbdf0a3f2cb5:$.foo.bar[0].baz"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 128,
    ///      "pattern":
    /// "^(?<token_config_id>[a-z0-9\\-]{32,36}):\\$(?<json_path>.*?)$",
    ///      "x-auditable": true
    ///    },
    ///    "type": {
    ///      "description": "The type of characteristic.",
    ///      "examples": [
    ///        "jwt"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "jwt"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldAuthIdCharacteristicJwtClaim {
        ///Claim location expressed as `$(token_config_id):$(json_path)`, where
        /// `token_config_id` is the ID of the token configuration used
        /// in validating the JWT, and `json_path` is a RFC 9535 JSONPath (https://goessner.net/articles/JsonPath/, https://www.rfc-editor.org/rfc/rfc9535.html).
        ///The JSONPath expression may be in dot or bracket notation, may only
        /// specify literal keys or array indexes, and must return a
        /// singleton value, which will be interpreted as a string.
        pub name: ApiShieldAuthIdCharacteristicJwtClaimName,
        ///The type of characteristic.
        #[serde(rename = "type")]
        pub type_: ApiShieldAuthIdCharacteristicJwtClaimType,
    }

    impl ApiShieldAuthIdCharacteristicJwtClaim {
        pub fn builder() -> crate::api::builder::ApiShieldAuthIdCharacteristicJwtClaim {
            Default::default()
        }
    }

    ///Claim location expressed as `$(token_config_id):$(json_path)`, where
    /// `token_config_id` is the ID of the token configuration used in
    /// validating the JWT, and `json_path` is a RFC 9535 JSONPath (https://goessner.net/articles/JsonPath/, https://www.rfc-editor.org/rfc/rfc9535.html).
    ///The JSONPath expression may be in dot or bracket notation, may only
    /// specify literal keys or array indexes, and must return a singleton
    /// value, which will be interpreted as a string.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Claim location expressed as `$(token_config_id):$(json_path)`, where `token_config_id` \nis the ID of the token configuration used in validating the JWT, and `json_path` is a RFC 9535 \nJSONPath (https://goessner.net/articles/JsonPath/, https://www.rfc-editor.org/rfc/rfc9535.html).\nThe JSONPath expression may be in dot or bracket notation, may only specify literal keys\nor array indexes, and must return a singleton value, which will be interpreted as a string.\n",
    ///  "examples": [
    ///    "e0de1a3a-8c2c-4f90-98d8-cbdf0a3f2cb5:$.foo.bar[0].baz"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 128,
    ///  "pattern":
    /// "^(?<token_config_id>[a-z0-9\\-]{32,36}):\\$(?<json_path>.*?)$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ApiShieldAuthIdCharacteristicJwtClaimName(::std::string::String);

    impl ::std::ops::Deref for ApiShieldAuthIdCharacteristicJwtClaimName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldAuthIdCharacteristicJwtClaimName> for ::std::string::String {
        fn from(value: ApiShieldAuthIdCharacteristicJwtClaimName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ApiShieldAuthIdCharacteristicJwtClaimName {
        type Err = crate::api::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            if value.chars().count() > 128usize {
                return Err("longer than 128 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new(
                        "^(?<token_config_id>[a-z0-9\\-]{32,36}):\\$(?<json_path>.*?)$",
                    )
                    .unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err ("doesn't match pattern \"^(?<token_config_id>[a-z0-9\\-]{32,36}):\\$(?<json_path>.*?)$\"" . into ()) ;
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldAuthIdCharacteristicJwtClaimName {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ApiShieldAuthIdCharacteristicJwtClaimName {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ApiShieldAuthIdCharacteristicJwtClaimName {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ApiShieldAuthIdCharacteristicJwtClaimName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::api::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The name of the characteristic field, i.e., the header or cookie name.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The name of the characteristic field, i.e., the header
    /// or cookie name.",
    ///  "examples": [
    ///    "authorization"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 128,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ApiShieldAuthIdCharacteristicName(::std::string::String);

    impl ::std::ops::Deref for ApiShieldAuthIdCharacteristicName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldAuthIdCharacteristicName> for ::std::string::String {
        fn from(value: ApiShieldAuthIdCharacteristicName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ApiShieldAuthIdCharacteristicName {
        type Err = crate::api::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            if value.chars().count() > 128usize {
                return Err("longer than 128 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldAuthIdCharacteristicName {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ApiShieldAuthIdCharacteristicName {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ApiShieldAuthIdCharacteristicName {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ApiShieldAuthIdCharacteristicName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::api::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ApiShieldAuthIdCharacteristics`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "anyOf": [
    ///      {
    ///        "$ref": "#/components/schemas/api-shield_auth_id_characteristic"
    ///      },
    ///      {
    ///        "$ref":
    /// "#/components/schemas/api-shield_auth_id_characteristic_jwt_claim"
    ///      }
    ///    ]
    ///  },
    ///  "maxItems": 10,
    ///  "uniqueItems": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldAuthIdCharacteristics(pub Vec<ApiShieldAuthIdCharacteristicsItem>);

    impl ::std::ops::Deref for ApiShieldAuthIdCharacteristics {
        type Target = Vec<ApiShieldAuthIdCharacteristicsItem>;
        fn deref(&self) -> &Vec<ApiShieldAuthIdCharacteristicsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldAuthIdCharacteristics>
        for Vec<ApiShieldAuthIdCharacteristicsItem>
    {
        fn from(value: ApiShieldAuthIdCharacteristics) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<Vec<ApiShieldAuthIdCharacteristicsItem>>
        for ApiShieldAuthIdCharacteristics
    {
        fn from(value: Vec<ApiShieldAuthIdCharacteristicsItem>) -> Self {
            Self(value)
        }
    }

    ///`ApiShieldAuthIdCharacteristicsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_auth_id_characteristic"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_auth_id_characteristic_jwt_claim"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldAuthIdCharacteristicsItem {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<ApiShieldAuthIdCharacteristic>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<ApiShieldAuthIdCharacteristicJwtClaim>,
    }

    impl ::std::default::Default for ApiShieldAuthIdCharacteristicsItem {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl ApiShieldAuthIdCharacteristicsItem {
        pub fn builder() -> crate::api::builder::ApiShieldAuthIdCharacteristicsItem {
            Default::default()
        }
    }

    ///The total number of auth-ids seen across this calculation.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The total number of auth-ids seen across this
    /// calculation.",
    ///  "readOnly": true,
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldAuthIdTokens(pub i64);

    impl ::std::ops::Deref for ApiShieldAuthIdTokens {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldAuthIdTokens> for i64 {
        fn from(value: ApiShieldAuthIdTokens) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ApiShieldAuthIdTokens {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldAuthIdTokens {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldAuthIdTokens {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldAuthIdTokens {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldAuthIdTokens {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ApiShieldBasicOperation`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "endpoint",
    ///    "host",
    ///    "method"
    ///  ],
    ///  "properties": {
    ///    "endpoint": {
    ///      "$ref": "#/components/schemas/api-shield_endpoint"
    ///    },
    ///    "host": {
    ///      "$ref": "#/components/schemas/api-shield_host"
    ///    },
    ///    "method": {
    ///      "$ref": "#/components/schemas/api-shield_method"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldBasicOperation {
        pub endpoint: ApiShieldEndpoint,
        pub host: ApiShieldHost,
        pub method: ApiShieldMethod,
    }

    impl ApiShieldBasicOperation {
        pub fn builder() -> crate::api::builder::ApiShieldBasicOperation {
            Default::default()
        }
    }

    ///Move rule to after rule with ID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Move rule to after rule with ID.",
    ///  "type": "object",
    ///  "properties": {
    ///    "before": {
    ///      "description": "Move rule to before rule with this ID.",
    ///      "examples": [
    ///        "0d9bf70c-92e1-4bb3-9411-34a3bcc59003"
    ///      ],
    ///      "type": "string",
    ///      "format": "uuid",
    ///      "maxLength": 36,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldBefore {
        ///Move rule to before rule with this ID.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub before: ::std::option::Option<::uuid::Uuid>,
    }

    impl ::std::default::Default for ApiShieldBefore {
        fn default() -> Self {
            Self {
                before: Default::default(),
            }
        }
    }

    impl ApiShieldBefore {
        pub fn builder() -> crate::api::builder::ApiShieldBefore {
            Default::default()
        }
    }

    ///Upper and lower bound for percentile estimate
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Upper and lower bound for percentile estimate",
    ///  "readOnly": true,
    ///  "type": "object",
    ///  "properties": {
    ///    "lower": {
    ///      "description": "Lower bound for percentile estimate",
    ///      "examples": [
    ///        20.5
    ///      ],
    ///      "type": "number",
    ///      "x-auditable": true
    ///    },
    ///    "upper": {
    ///      "description": "Upper bound for percentile estimate",
    ///      "examples": [
    ///        30.4
    ///      ],
    ///      "type": "number",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldConfidenceIntervalsBounds {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lower: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub upper: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for ApiShieldConfidenceIntervalsBounds {
        fn default() -> Self {
            Self {
                lower: Default::default(),
                upper: Default::default(),
            }
        }
    }

    impl ApiShieldConfidenceIntervalsBounds {
        pub fn builder() -> crate::api::builder::ApiShieldConfidenceIntervalsBounds {
            Default::default()
        }
    }

    ///`ApiShieldConfiguration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "auth_id_characteristics"
    ///  ],
    ///  "properties": {
    ///    "auth_id_characteristics": {
    ///      "$ref": "#/components/schemas/api-shield_auth_id_characteristics"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldConfiguration {
        pub auth_id_characteristics: ApiShieldAuthIdCharacteristics,
    }

    impl ApiShieldConfiguration {
        pub fn builder() -> crate::api::builder::ApiShieldConfiguration {
            Default::default()
        }
    }

    ///`ApiShieldConfigurationSingleResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/api-shield_configuration"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldConfigurationSingleResponse {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        pub result: ApiShieldConfiguration,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldConfigurationSingleResponse {
        pub fn builder() -> crate::api::builder::ApiShieldConfigurationSingleResponse {
            Default::default()
        }
    }

    ///HTTP request cookie
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "HTTP request cookie",
    ///  "examples": [
    ///    "http.request.cookies[\"Authorization\"][0]"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^http.request.cookies\\[.*?\\]\\[\\d+\\]$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ApiShieldCookie(::std::string::String);

    impl ::std::ops::Deref for ApiShieldCookie {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldCookie> for ::std::string::String {
        fn from(value: ApiShieldCookie) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ApiShieldCookie {
        type Err = crate::api::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^http.request.cookies\\[.*?\\]\\[\\d+\\]$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err(
                    "doesn't match pattern \"^http.request.cookies\\[.*?\\]\\[\\d+\\]$\"".into(),
                );
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldCookie {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ApiShieldCookie {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ApiShieldCookie {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ApiShieldCookie {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::api::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ApiShieldCreateSingleRuleRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "description": "A Token Validation rule that can enforce security
    /// policies using JWT Tokens.",
    ///      "type": "object",
    ///      "required": [
    ///        "action",
    ///        "description",
    ///        "enabled",
    ///        "expression",
    ///        "selector",
    ///        "title"
    ///      ]
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_rule-properties"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldCreateSingleRuleRequest {
        pub action: ApiShieldAction,
        pub description: ApiShieldSchemasDescription,
        pub enabled: ApiShieldEnabled,
        pub expression: ApiShieldExpression,
        pub selector: ApiShieldSelector,
        pub title: ApiShieldSchemasTitle,
    }

    impl ApiShieldCreateSingleRuleRequest {
        pub fn builder() -> crate::api::builder::ApiShieldCreateSingleRuleRequest {
            Default::default()
        }
    }

    ///`ApiShieldCredentials`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "keys"
    ///  ],
    ///  "properties": {
    ///    "keys": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/api-shield_credentials-JWT-Key"
    ///      },
    ///      "maxItems": 4,
    ///      "minItems": 1
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldCredentials {
        pub keys: ::std::vec::Vec<ApiShieldCredentialsJwtKey>,
    }

    impl ApiShieldCredentials {
        pub fn builder() -> crate::api::builder::ApiShieldCredentials {
            Default::default()
        }
    }

    ///JSON representation of a JWKS key.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "JSON representation of a JWKS key.",
    ///  "examples": [
    ///    {
    ///      "alg": "ES256",
    ///      "crv": "P-256",
    ///      "kid": "38013f13-c266-4eec-a72a-92ec92779f21",
    ///      "kty": "EC",
    ///      "x": "KN53JRwN3wCjm2o39bvZUX2VdrsHzS8pxOAGjm8m7EQ",
    ///      "y": "lnkkzIxaveggz-HFhcMWW15nxvOj0Z_uQsXbpK0GFcY"
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_credentials-JWT-Key-RSA"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_credentials-JWT-Key-EC-ES256"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_credentials-JWT-Key-EC-ES384"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ApiShieldCredentialsJwtKey {
        Rsa(ApiShieldCredentialsJwtKeyRsa),
        EcEs256(ApiShieldCredentialsJwtKeyEcEs256),
        EcEs384(ApiShieldCredentialsJwtKeyEcEs384),
    }

    impl ::std::convert::From<ApiShieldCredentialsJwtKeyRsa> for ApiShieldCredentialsJwtKey {
        fn from(value: ApiShieldCredentialsJwtKeyRsa) -> Self {
            Self::Rsa(value)
        }
    }

    impl ::std::convert::From<ApiShieldCredentialsJwtKeyEcEs256> for ApiShieldCredentialsJwtKey {
        fn from(value: ApiShieldCredentialsJwtKeyEcEs256) -> Self {
            Self::EcEs256(value)
        }
    }

    impl ::std::convert::From<ApiShieldCredentialsJwtKeyEcEs384> for ApiShieldCredentialsJwtKey {
        fn from(value: ApiShieldCredentialsJwtKeyEcEs384) -> Self {
            Self::EcEs384(value)
        }
    }

    ///`ApiShieldCredentialsJwtKeyCommon`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "kid"
    ///  ],
    ///  "properties": {
    ///    "kid": {
    ///      "description": "Key ID",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldCredentialsJwtKeyCommon {
        ///Key ID
        pub kid: ::std::string::String,
    }

    impl ApiShieldCredentialsJwtKeyCommon {
        pub fn builder() -> crate::api::builder::ApiShieldCredentialsJwtKeyCommon {
            Default::default()
        }
    }

    ///`ApiShieldCredentialsJwtKeyEcCommon`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "kty",
    ///    "x",
    ///    "y"
    ///  ],
    ///  "properties": {
    ///    "kty": {
    ///      "description": "Key Type",
    ///      "type": "string",
    ///      "enum": [
    ///        "EC"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "x": {
    ///      "description": "X EC coordinate",
    ///      "type": "string",
    ///      "x-auditable": false
    ///    },
    ///    "y": {
    ///      "description": "Y EC coordinate",
    ///      "type": "string",
    ///      "x-auditable": false
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldCredentialsJwtKeyEcCommon {
        ///Key Type
        pub kty: ApiShieldCredentialsJwtKeyEcCommonKty,
        ///X EC coordinate
        pub x: ::std::string::String,
        ///Y EC coordinate
        pub y: ::std::string::String,
    }

    impl ApiShieldCredentialsJwtKeyEcCommon {
        pub fn builder() -> crate::api::builder::ApiShieldCredentialsJwtKeyEcCommon {
            Default::default()
        }
    }

    ///JSON representation of an ES256 key
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "JSON representation of an ES256 key",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_credentials-JWT-Key-common"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_credentials-JWT-Key-EC-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "alg",
    ///        "crv"
    ///      ],
    ///      "properties": {
    ///        "alg": {
    ///          "description": "Algorithm",
    ///          "type": "string",
    ///          "enum": [
    ///            "ES256"
    ///          ],
    ///          "x-auditable": true
    ///        },
    ///        "crv": {
    ///          "description": "Curve",
    ///          "type": "string",
    ///          "enum": [
    ///            "P-256"
    ///          ],
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldCredentialsJwtKeyEcEs256 {
        ///Algorithm
        pub alg: ApiShieldCredentialsJwtKeyEcEs256Alg,
        ///Curve
        pub crv: ApiShieldCredentialsJwtKeyEcEs256Crv,
        ///Key ID
        pub kid: ::std::string::String,
        ///Key Type
        pub kty: ApiShieldCredentialsJwtKeyEcEs256Kty,
        ///X EC coordinate
        pub x: ::std::string::String,
        ///Y EC coordinate
        pub y: ::std::string::String,
    }

    impl ApiShieldCredentialsJwtKeyEcEs256 {
        pub fn builder() -> crate::api::builder::ApiShieldCredentialsJwtKeyEcEs256 {
            Default::default()
        }
    }

    ///JSON representation of an ES384 key
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "JSON representation of an ES384 key",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_credentials-JWT-Key-common"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_credentials-JWT-Key-EC-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "alg",
    ///        "crv"
    ///      ],
    ///      "properties": {
    ///        "alg": {
    ///          "description": "Algorithm",
    ///          "type": "string",
    ///          "enum": [
    ///            "ES384"
    ///          ],
    ///          "x-auditable": true
    ///        },
    ///        "crv": {
    ///          "description": "Curve",
    ///          "type": "string",
    ///          "enum": [
    ///            "P-384"
    ///          ],
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldCredentialsJwtKeyEcEs384 {
        ///Algorithm
        pub alg: ApiShieldCredentialsJwtKeyEcEs384Alg,
        ///Curve
        pub crv: ApiShieldCredentialsJwtKeyEcEs384Crv,
        ///Key ID
        pub kid: ::std::string::String,
        ///Key Type
        pub kty: ApiShieldCredentialsJwtKeyEcEs384Kty,
        ///X EC coordinate
        pub x: ::std::string::String,
        ///Y EC coordinate
        pub y: ::std::string::String,
    }

    impl ApiShieldCredentialsJwtKeyEcEs384 {
        pub fn builder() -> crate::api::builder::ApiShieldCredentialsJwtKeyEcEs384 {
            Default::default()
        }
    }

    ///JSON representation of an RSA key.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "JSON representation of an RSA key.",
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_credentials-JWT-Key-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "alg",
    ///        "e",
    ///        "kty",
    ///        "n"
    ///      ],
    ///      "properties": {
    ///        "alg": {
    ///          "description": "Algorithm",
    ///          "type": "string",
    ///          "enum": [
    ///            "RS256",
    ///            "RS384",
    ///            "RS512",
    ///            "PS256",
    ///            "PS384",
    ///            "PS512"
    ///          ],
    ///          "x-auditable": true
    ///        },
    ///        "e": {
    ///          "description": "RSA exponent",
    ///          "type": "string",
    ///          "x-auditable": false
    ///        },
    ///        "kty": {
    ///          "description": "Key Type",
    ///          "type": "string",
    ///          "enum": [
    ///            "RSA"
    ///          ],
    ///          "x-auditable": true
    ///        },
    ///        "n": {
    ///          "description": "RSA modulus",
    ///          "type": "string",
    ///          "x-auditable": false
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldCredentialsJwtKeyRsa {
        ///Algorithm
        pub alg: ApiShieldCredentialsJwtKeyRsaAlg,
        ///RSA exponent
        pub e: ::std::string::String,
        ///Key ID
        pub kid: ::std::string::String,
        ///Key Type
        pub kty: ApiShieldCredentialsJwtKeyRsaKty,
        ///RSA modulus
        pub n: ::std::string::String,
    }

    impl ApiShieldCredentialsJwtKeyRsa {
        pub fn builder() -> crate::api::builder::ApiShieldCredentialsJwtKeyRsa {
            Default::default()
        }
    }

    ///The number of data points used for the threshold suggestion calculation.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of data points used for the threshold
    /// suggestion calculation.",
    ///  "readOnly": true,
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldDataPoints(pub i64);

    impl ::std::ops::Deref for ApiShieldDataPoints {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldDataPoints> for i64 {
        fn from(value: ApiShieldDataPoints) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ApiShieldDataPoints {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldDataPoints {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldDataPoints {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldDataPoints {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldDataPoints {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ApiShieldDescription`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "Long description for Token Validation Configuration"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 500,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ApiShieldDescription(::std::string::String);

    impl ::std::ops::Deref for ApiShieldDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldDescription> for ::std::string::String {
        fn from(value: ApiShieldDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ApiShieldDescription {
        type Err = crate::api::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            if value.chars().count() > 500usize {
                return Err("longer than 500 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldDescription {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ApiShieldDescription {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ApiShieldDescription {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ApiShieldDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::api::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ApiShieldDiscoveryOperation`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "id",
    ///        "last_updated",
    ///        "origin",
    ///        "state"
    ///      ],
    ///      "properties": {
    ///        "features": {
    ///          "$ref": "#/components/schemas/api-shield_traffic_stats"
    ///        },
    ///        "id": {
    ///          "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///        },
    ///        "last_updated": {
    ///          "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///        },
    ///        "origin": {
    ///          "description": "API discovery engine(s) that discovered this
    /// operation",
    ///          "type": "array",
    ///          "items": {
    ///            "$ref":
    /// "#/components/schemas/api-shield_api_discovery_origin"
    ///          }
    ///        },
    ///        "state": {
    ///          "$ref": "#/components/schemas/api-shield_api_discovery_state"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_basic_operation"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldDiscoveryOperation {
        pub endpoint: ApiShieldEndpoint,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub features: ::std::option::Option<ApiShieldTrafficStats>,
        pub host: ApiShieldHost,
        pub id: ApiShieldSchemasUuid,
        pub last_updated: ApiShieldSchemasTimestamp,
        pub method: ApiShieldMethod,
        ///API discovery engine(s) that discovered this operation
        pub origin: ::std::vec::Vec<ApiShieldApiDiscoveryOrigin>,
        pub state: ApiShieldApiDiscoveryState,
    }

    impl ApiShieldDiscoveryOperation {
        pub fn builder() -> crate::api::builder::ApiShieldDiscoveryOperation {
            Default::default()
        }
    }

    ///`ApiShieldEditSingleRuleRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_rule-properties"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "position": {
    ///          "$ref": "#/components/schemas/api-shield_position"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldEditSingleRuleRequest {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub action: ::std::option::Option<ApiShieldAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<ApiShieldSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<ApiShieldEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expression: ::std::option::Option<ApiShieldExpression>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub position: ::std::option::Option<ApiShieldPosition>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub selector: ::std::option::Option<ApiShieldSelector>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub title: ::std::option::Option<ApiShieldSchemasTitle>,
    }

    impl ::std::default::Default for ApiShieldEditSingleRuleRequest {
        fn default() -> Self {
            Self {
                action: Default::default(),
                description: Default::default(),
                enabled: Default::default(),
                expression: Default::default(),
                position: Default::default(),
                selector: Default::default(),
                title: Default::default(),
            }
        }
    }

    impl ApiShieldEditSingleRuleRequest {
        pub fn builder() -> crate::api::builder::ApiShieldEditSingleRuleRequest {
            Default::default()
        }
    }

    ///Toggle rule on or off.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Toggle rule on or off.",
    ///  "examples": [
    ///    true
    ///  ],
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldEnabled(pub bool);

    impl ::std::ops::Deref for ApiShieldEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldEnabled> for bool {
        fn from(value: ApiShieldEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ApiShieldEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ApiShieldGlobalSettingChangeBase`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "validation_default_mitigation_action": {
    ///      "description": "The default mitigation action used\nMitigation
    /// actions are as follows:\n\n  - `\"log\"` - log request when request does
    /// not conform to schema\n  - `\"block\"` - deny access to the site when
    /// request does not conform to schema\n  - `\"none\"` - skip running schema
    /// validation\n",
    ///      "examples": [
    ///        "block"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "none",
    ///        "log",
    ///        "block"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "validation_override_mitigation_action": {
    ///      "description": "When set, this overrides both zone level and
    /// operation level mitigation actions.\n\n  - `\"none\"` - skip running
    /// schema validation entirely for the request\n  - `null` - clears any
    /// existing override\n",
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        "none",
    ///        null
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldGlobalSettingChangeBase {
        ///The default mitigation action used
        ///Mitigation actions are as follows:
        ///
        ///  - `"log"` - log request when request does not conform to schema
        ///  - `"block"` - deny access to the site when request does not conform
        ///    to schema
        ///  - `"none"` - skip running schema validation
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_default_mitigation_action: ::std::option::Option<
            ApiShieldGlobalSettingChangeBaseValidationDefaultMitigationAction,
        >,
        ///When set, this overrides both zone level and operation level
        /// mitigation actions.
        ///
        ///  - `"none"` - skip running schema validation entirely for the
        ///    request
        ///  - `null` - clears any existing override
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_override_mitigation_action: ::std::option::Option<
            ApiShieldGlobalSettingChangeBaseValidationOverrideMitigationAction,
        >,
    }

    impl ::std::default::Default for ApiShieldGlobalSettingChangeBase {
        fn default() -> Self {
            Self {
                validation_default_mitigation_action: Default::default(),
                validation_override_mitigation_action: Default::default(),
            }
        }
    }

    impl ApiShieldGlobalSettingChangeBase {
        pub fn builder() -> crate::api::builder::ApiShieldGlobalSettingChangeBase {
            Default::default()
        }
    }

    ///`ApiShieldGlobalSettings`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "validation_default_mitigation_action"
    ///  ],
    ///  "properties": {
    ///    "validation_default_mitigation_action": {
    ///      "description": "The default mitigation action used\n\nMitigation
    /// actions are as follows:\n\n  - `log` - log request when request does not
    /// conform to schema\n  - `block` - deny access to the site when request
    /// does not conform to schema\n  - `none` - skip running schema
    /// validation\n",
    ///      "examples": [
    ///        "block"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "none",
    ///        "log",
    ///        "block"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "validation_override_mitigation_action": {
    ///      "description": "When not null, this overrides global both zone
    /// level and operation level mitigation actions. This can serve as a quick
    /// way to disable schema validation for the whole zone.\n\n  - `\"none\"`
    /// will skip running schema validation entirely for the request\n",
    ///      "type": "string",
    ///      "enum": [
    ///        "none"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldGlobalSettings {
        ///The default mitigation action used
        ///
        ///Mitigation actions are as follows:
        ///
        ///  - `log` - log request when request does not conform to schema
        ///  - `block` - deny access to the site when request does not conform
        ///    to schema
        ///  - `none` - skip running schema validation
        pub validation_default_mitigation_action:
            ApiShieldGlobalSettingsValidationDefaultMitigationAction,
        ///When not null, this overrides global both zone level and operation
        /// level mitigation actions. This can serve as a quick way to disable
        /// schema validation for the whole zone.
        ///
        ///  - `"none"` will skip running schema validation entirely for the
        ///    request
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_override_mitigation_action:
            ::std::option::Option<ApiShieldGlobalSettingsValidationOverrideMitigationAction>,
    }

    impl ApiShieldGlobalSettings {
        pub fn builder() -> crate::api::builder::ApiShieldGlobalSettings {
            Default::default()
        }
    }

    ///HTTP request header (must be lowercase)
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "HTTP request header (must be lowercase)",
    ///  "examples": [
    ///    "http.request.headers[\"x-auth\"][0]"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^http.request.headers\\[.*?\\]\\[\\d+\\]$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ApiShieldHeader(::std::string::String);

    impl ::std::ops::Deref for ApiShieldHeader {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldHeader> for ::std::string::String {
        fn from(value: ApiShieldHeader) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ApiShieldHeader {
        type Err = crate::api::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^http.request.headers\\[.*?\\]\\[\\d+\\]$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err(
                    "doesn't match pattern \"^http.request.headers\\[.*?\\]\\[\\d+\\]$\"".into(),
                );
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldHeader {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ApiShieldHeader {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ApiShieldHeader {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ApiShieldHeader {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::api::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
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
    pub struct ApiShieldIdentifier(::std::string::String);

    impl ::std::ops::Deref for ApiShieldIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldIdentifier> for ::std::string::String {
        fn from(value: ApiShieldIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ApiShieldIdentifier {
        type Err = crate::api::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldIdentifier {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ApiShieldIdentifier {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ApiShieldIdentifier {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ApiShieldIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::api::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ApiShieldIndex`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "index"
    ///  ],
    ///  "properties": {
    ///    "index": {
    ///      "description": "Move rule to this position",
    ///      "examples": [
    ///        2
    ///      ],
    ///      "type": "integer",
    ///      "minimum": 1.0,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldIndex {
        ///Move rule to this position
        pub index: ::std::num::NonZeroU64,
    }

    impl ApiShieldIndex {
        pub fn builder() -> crate::api::builder::ApiShieldIndex {
            Default::default()
        }
    }

    ///`ApiShieldMessages`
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
    pub struct ApiShieldMessages(pub ::std::vec::Vec<ApiShieldMessagesItem>);

    impl ::std::ops::Deref for ApiShieldMessages {
        type Target = ::std::vec::Vec<ApiShieldMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<ApiShieldMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldMessages> for ::std::vec::Vec<ApiShieldMessagesItem> {
        fn from(value: ApiShieldMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ApiShieldMessagesItem>> for ApiShieldMessages {
        fn from(value: ::std::vec::Vec<ApiShieldMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`ApiShieldMessagesItem`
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
    pub struct ApiShieldMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<ApiShieldMessagesItemSource>,
    }

    impl ApiShieldMessagesItem {
        pub fn builder() -> crate::api::builder::ApiShieldMessagesItem {
            Default::default()
        }
    }

    ///`ApiShieldMessagesItemSource`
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
    pub struct ApiShieldMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for ApiShieldMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl ApiShieldMessagesItemSource {
        pub fn builder() -> crate::api::builder::ApiShieldMessagesItemSource {
            Default::default()
        }
    }

    ///`ApiShieldMultipleOperationResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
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
    ///            "$ref": "#/components/schemas/api-shield_operation"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldMultipleOperationResponse {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        pub result: ::std::vec::Vec<ApiShieldOperation>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldMultipleOperationResponse {
        pub fn builder() -> crate::api::builder::ApiShieldMultipleOperationResponse {
            Default::default()
        }
    }

    ///`ApiShieldMultipleOperationResponsePaginated`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-collection"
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
    ///            "allOf": [
    ///              {
    ///                "$ref": "#/components/schemas/api-shield_operation"
    ///              }
    ///            ]
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldMultipleOperationResponsePaginated {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        pub result: ::std::vec::Vec<ApiShieldOperation>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info:
            ::std::option::Option<ApiShieldMultipleOperationResponsePaginatedResultInfo>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldMultipleOperationResponsePaginated {
        pub fn builder() -> crate::api::builder::ApiShieldMultipleOperationResponsePaginated {
            Default::default()
        }
    }

    ///`ApiShieldMultipleOperationResponsePaginatedResultInfo`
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
    pub struct ApiShieldMultipleOperationResponsePaginatedResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub count: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub per_page: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub total_count: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for ApiShieldMultipleOperationResponsePaginatedResultInfo {
        fn default() -> Self {
            Self {
                count: Default::default(),
                page: Default::default(),
                per_page: Default::default(),
                total_count: Default::default(),
            }
        }
    }

    impl ApiShieldMultipleOperationResponsePaginatedResultInfo {
        pub fn builder() -> crate::api::builder::ApiShieldMultipleOperationResponsePaginatedResultInfo {
            Default::default()
        }
    }

    ///`ApiShieldObjectWithOperationId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "operation_id"
    ///  ],
    ///  "properties": {
    ///    "operation_id": {
    ///      "allOf": [
    ///        {
    ///          "description": "The ID of the operation",
    ///          "type": "string",
    ///          "x-auditable": true
    ///        },
    ///        {
    ///          "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldObjectWithOperationId {
        pub operation_id: ApiShieldSchemasUuid,
    }

    impl ApiShieldObjectWithOperationId {
        pub fn builder() -> crate::api::builder::ApiShieldObjectWithOperationId {
            Default::default()
        }
    }

    ///When set, this applies a mitigation action to this operation
    ///
    ///  - `log` log request when request does not conform to schema for this
    ///    operation
    ///  - `block` deny access to the site when request does not conform to
    ///    schema for this operation
    ///  - `none` will skip mitigation for this operation
    ///  - `null` indicates that no operation level mitigation is in place, see
    ///    Zone Level Schema Validation Settings for mitigation action that will
    ///    be applied
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When set, this applies a mitigation action to this
    /// operation\n\n  - `log` log request when request does not conform to
    /// schema for this operation\n  - `block` deny access to the site when
    /// request does not conform to schema for this operation\n  - `none` will
    /// skip mitigation for this operation\n  - `null` indicates that no
    /// operation level mitigation is in place, see Zone Level Schema Validation
    /// Settings for mitigation action that will be applied\n",
    ///  "examples": [
    ///    "block"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "enum": [
    ///    "log",
    ///    "block",
    ///    "none",
    ///    null
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldOldOperationMitigationAction(
        pub ::std::option::Option<ApiShieldOldOperationMitigationActionInner>,
    );

    impl ::std::ops::Deref for ApiShieldOldOperationMitigationAction {
        type Target = ::std::option::Option<ApiShieldOldOperationMitigationActionInner>;
        fn deref(&self) -> &::std::option::Option<ApiShieldOldOperationMitigationActionInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldOldOperationMitigationAction>
        for ::std::option::Option<ApiShieldOldOperationMitigationActionInner>
    {
        fn from(value: ApiShieldOldOperationMitigationAction) -> Self {
            value.0
        }
    }

    ///`ApiShieldOldOperationSchemaValidationSettings`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "mitigation_action": {
    ///      "$ref":
    /// "#/components/schemas/api-shield_old_operation_mitigation_action"
    ///    },
    ///    "operation_id": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldOperationSchemaValidationSettings {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mitigation_action: ::std::option::Option<ApiShieldOldOperationMitigationAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub operation_id: ::std::option::Option<ApiShieldSchemasUuid>,
    }

    impl ::std::default::Default for ApiShieldOldOperationSchemaValidationSettings {
        fn default() -> Self {
            Self {
                mitigation_action: Default::default(),
                operation_id: Default::default(),
            }
        }
    }

    impl ApiShieldOldOperationSchemaValidationSettings {
        pub fn builder() -> crate::api::builder::ApiShieldOldOperationSchemaValidationSettings {
            Default::default()
        }
    }

    ///`ApiShieldOldOperationSchemaValidationSettingsModifyRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "mitigation_action": {
    ///      "$ref":
    /// "#/components/schemas/api-shield_old_operation_mitigation_action"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldOperationSchemaValidationSettingsModifyRequest {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mitigation_action: ::std::option::Option<ApiShieldOldOperationMitigationAction>,
    }

    impl ::std::default::Default for ApiShieldOldOperationSchemaValidationSettingsModifyRequest {
        fn default() -> Self {
            Self {
                mitigation_action: Default::default(),
            }
        }
    }

    impl ApiShieldOldOperationSchemaValidationSettingsModifyRequest {
        pub fn builder() -> crate::api::builder::ApiShieldOldOperationSchemaValidationSettingsModifyRequest {
            Default::default()
        }
    }

    ///`ApiShieldOldOperationSchemaValidationSettingsMultipleRequest`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "3818d821-5901-4147-a474-f5f5aec1d54e": {
    ///        "mitigation_action": "log"
    ///      },
    ///      "b17c8043-99a0-4202-b7d9-8f7cdbee02cd": {
    ///        "mitigation_action": "block"
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "$ref":
    /// "#/components/schemas/
    /// api-shield_old_operation_schema_validation_settings_multiple_request_entry"
    ///
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldOldOperationSchemaValidationSettingsMultipleRequest(
        pub  ::std::collections::HashMap<
            ::std::string::String,
            ApiShieldOldOperationSchemaValidationSettingsMultipleRequestEntry,
        >,
    );

    impl ::std::ops::Deref for ApiShieldOldOperationSchemaValidationSettingsMultipleRequest {
        type Target = ::std::collections::HashMap<
            ::std::string::String,
            ApiShieldOldOperationSchemaValidationSettingsMultipleRequestEntry,
        >;
        fn deref(
            &self,
        ) -> &::std::collections::HashMap<
            ::std::string::String,
            ApiShieldOldOperationSchemaValidationSettingsMultipleRequestEntry,
        > {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldOldOperationSchemaValidationSettingsMultipleRequest>
        for ::std::collections::HashMap<
            ::std::string::String,
            ApiShieldOldOperationSchemaValidationSettingsMultipleRequestEntry,
        >
    {
        fn from(value: ApiShieldOldOperationSchemaValidationSettingsMultipleRequest) -> Self {
            value.0
        }
    }

    ///Operation ID to mitigation action mappings
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Operation ID to mitigation action mappings",
    ///  "type": "object",
    ///  "properties": {
    ///    "mitigation_action": {
    ///      "$ref":
    /// "#/components/schemas/api-shield_old_operation_mitigation_action"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldOperationSchemaValidationSettingsMultipleRequestEntry {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mitigation_action: ::std::option::Option<ApiShieldOldOperationMitigationAction>,
    }

    impl ::std::default::Default for ApiShieldOldOperationSchemaValidationSettingsMultipleRequestEntry {
        fn default() -> Self {
            Self {
                mitigation_action: Default::default(),
            }
        }
    }

    impl ApiShieldOldOperationSchemaValidationSettingsMultipleRequestEntry {
        pub fn builder(
        ) -> crate::api::builder::ApiShieldOldOperationSchemaValidationSettingsMultipleRequestEntry {
            Default::default()
        }
    }

    ///`ApiShieldOldPublicSchema`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "kind",
    ///    "name",
    ///    "schema_id"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/api-shield_old_kind"
    ///    },
    ///    "name": {
    ///      "description": "Name of the schema",
    ///      "examples": [
    ///        "petstore schema"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "schema_id": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///    },
    ///    "source": {
    ///      "description": "Source of the schema",
    ///      "examples": [
    ///        "<schema file bytes>"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "validation_enabled": {
    ///      "$ref": "#/components/schemas/api-shield_old_validation_enabled"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldPublicSchema {
        pub created_at: ApiShieldSchemasTimestamp,
        pub kind: ApiShieldOldKind,
        ///Name of the schema
        pub name: ::std::string::String,
        pub schema_id: ApiShieldSchemasUuid,
        ///Source of the schema
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_enabled: ::std::option::Option<ApiShieldOldValidationEnabled>,
    }

    impl ApiShieldOldPublicSchema {
        pub fn builder() -> crate::api::builder::ApiShieldOldPublicSchema {
            Default::default()
        }
    }

    ///`ApiShieldOldResponseUserSchemasHosts`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "hosts",
    ///    "name",
    ///    "schema_id"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///    },
    ///    "hosts": {
    ///      "description": "Hosts serving the schema, e.g zone.host.com",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "name": {
    ///      "description": "Name of the schema",
    ///      "examples": [
    ///        "petstore schema"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "schema_id": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldResponseUserSchemasHosts {
        pub created_at: ApiShieldSchemasTimestamp,
        ///Hosts serving the schema, e.g zone.host.com
        pub hosts: ::std::vec::Vec<::std::string::String>,
        ///Name of the schema
        pub name: ::std::string::String,
        pub schema_id: ApiShieldSchemasUuid,
    }

    impl ApiShieldOldResponseUserSchemasHosts {
        pub fn builder() -> crate::api::builder::ApiShieldOldResponseUserSchemasHosts {
            Default::default()
        }
    }

    ///`ApiShieldOldSchemaUploadDetailsErrorsCritical`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "critical": {
    ///      "description": "Diagnostic critical error events that occurred
    /// during processing.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/api-shield_old_schema_upload_log_event"
    ///      }
    ///    },
    ///    "errors": {
    ///      "description": "Diagnostic error events that occurred during
    /// processing.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/api-shield_old_schema_upload_log_event"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldSchemaUploadDetailsErrorsCritical {
        ///Diagnostic critical error events that occurred during processing.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub critical: ::std::vec::Vec<ApiShieldOldSchemaUploadLogEvent>,
        ///Diagnostic error events that occurred during processing.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub errors: ::std::vec::Vec<ApiShieldOldSchemaUploadLogEvent>,
    }

    impl ::std::default::Default for ApiShieldOldSchemaUploadDetailsErrorsCritical {
        fn default() -> Self {
            Self {
                critical: Default::default(),
                errors: Default::default(),
            }
        }
    }

    impl ApiShieldOldSchemaUploadDetailsErrorsCritical {
        pub fn builder() -> crate::api::builder::ApiShieldOldSchemaUploadDetailsErrorsCritical {
            Default::default()
        }
    }

    ///`ApiShieldOldSchemaUploadDetailsWarningsOnly`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "warnings": {
    ///      "description": "Diagnostic warning events that occurred during
    /// processing. These events are non-critical errors found within the
    /// schema.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/api-shield_old_schema_upload_log_event"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldSchemaUploadDetailsWarningsOnly {
        ///Diagnostic warning events that occurred during processing. These
        /// events are non-critical errors found within the schema.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub warnings: ::std::vec::Vec<ApiShieldOldSchemaUploadLogEvent>,
    }

    impl ::std::default::Default for ApiShieldOldSchemaUploadDetailsWarningsOnly {
        fn default() -> Self {
            Self {
                warnings: Default::default(),
            }
        }
    }

    impl ApiShieldOldSchemaUploadDetailsWarningsOnly {
        pub fn builder() -> crate::api::builder::ApiShieldOldSchemaUploadDetailsWarningsOnly {
            Default::default()
        }
    }

    ///`ApiShieldOldSchemaUploadFailure`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_api-response-common-failure"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "upload_details": {
    ///          "$ref":
    /// "#/components/schemas/
    /// api-shield_old_schema_upload_details_errors_critical"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldSchemaUploadFailure {
        pub errors: ::std::vec::Vec<ApiShieldOldSchemaUploadFailureErrorsItem>,
        pub messages: ApiShieldMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub upload_details: ::std::option::Option<ApiShieldOldSchemaUploadDetailsErrorsCritical>,
    }

    impl ApiShieldOldSchemaUploadFailure {
        pub fn builder() -> crate::api::builder::ApiShieldOldSchemaUploadFailure {
            Default::default()
        }
    }

    ///`ApiShieldOldSchemaUploadFailureErrorsItem`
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
    pub struct ApiShieldOldSchemaUploadFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<ApiShieldOldSchemaUploadFailureErrorsItemSource>,
    }

    impl ApiShieldOldSchemaUploadFailureErrorsItem {
        pub fn builder() -> crate::api::builder::ApiShieldOldSchemaUploadFailureErrorsItem {
            Default::default()
        }
    }

    ///`ApiShieldOldSchemaUploadFailureErrorsItemSource`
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
    pub struct ApiShieldOldSchemaUploadFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for ApiShieldOldSchemaUploadFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl ApiShieldOldSchemaUploadFailureErrorsItemSource {
        pub fn builder() -> crate::api::builder::ApiShieldOldSchemaUploadFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`ApiShieldOldSchemaUploadLogEvent`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "code"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "description": "Code that identifies the event that occurred.",
    ///      "examples": [
    ///        28
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "locations": {
    ///      "description": "JSONPath location(s) in the schema where these events were encountered.  See [https://goessner.net/articles/JsonPath/](https://goessner.net/articles/JsonPath/) for JSONPath specification.",
    ///      "type": "array",
    ///      "items": {
    ///        "description": "JSONPath location in the schema where these events were encountered.  See [https://goessner.net/articles/JsonPath/](https://goessner.net/articles/JsonPath/) for JSONPath specification.",
    ///        "examples": [
    ///          ".paths[\"/user/{username}\"].put"
    ///        ],
    ///        "type": "string",
    ///        "x-auditable": true
    ///      }
    ///    },
    ///    "message": {
    ///      "description": "Diagnostic message that describes the event.",
    ///      "examples": [
    ///        "unsupported media type: application/octet-stream"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldSchemaUploadLogEvent {
        ///Code that identifies the event that occurred.
        pub code: i64,
        ///JSONPath location(s) in the schema where these events were encountered.  See [https://goessner.net/articles/JsonPath/](https://goessner.net/articles/JsonPath/) for JSONPath specification.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub locations: ::std::vec::Vec<::std::string::String>,
        ///Diagnostic message that describes the event.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub message: ::std::option::Option<::std::string::String>,
    }

    impl ApiShieldOldSchemaUploadLogEvent {
        pub fn builder() -> crate::api::builder::ApiShieldOldSchemaUploadLogEvent {
            Default::default()
        }
    }

    ///`ApiShieldOldSchemaUploadResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "schema"
    ///  ],
    ///  "properties": {
    ///    "schema": {
    ///      "$ref": "#/components/schemas/api-shield_old_public_schema"
    ///    },
    ///    "upload_details": {
    ///      "$ref":
    /// "#/components/schemas/
    /// api-shield_old_schema_upload_details_warnings_only"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldSchemaUploadResponse {
        pub schema: ApiShieldOldPublicSchema,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub upload_details: ::std::option::Option<ApiShieldOldSchemaUploadDetailsWarningsOnly>,
    }

    impl ApiShieldOldSchemaUploadResponse {
        pub fn builder() -> crate::api::builder::ApiShieldOldSchemaUploadResponse {
            Default::default()
        }
    }

    ///The default mitigation action used when there is no mitigation action
    /// defined on the operation Mitigation actions are as follows:
    ///
    ///  * `log` - log request when request does not conform to schema
    ///  * `block` - deny access to the site when request does not conform to
    ///    schema
    ///
    ///A special value of of `none` will skip running schema validation
    /// entirely for the request when there is no mitigation action defined on
    /// the operation
    ///
    ///`null` will have no effect.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The default mitigation action used when there is no
    /// mitigation action defined on the operation\nMitigation actions are as
    /// follows:\n\n  * `log` - log request when request does not conform to
    /// schema\n  * `block` - deny access to the site when request does not
    /// conform to schema\n\nA special value of of `none` will skip running
    /// schema validation entirely for the request when there is no mitigation
    /// action defined on the operation\n\n`null` will have no effect.\n",
    ///  "examples": [
    ///    "block"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "enum": [
    ///    "none",
    ///    "log",
    ///    "block",
    ///    null
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldOldValidationDefaultMitigationActionPatch(
        pub ::std::option::Option<ApiShieldOldValidationDefaultMitigationActionPatchInner>,
    );

    impl ::std::ops::Deref for ApiShieldOldValidationDefaultMitigationActionPatch {
        type Target =
            ::std::option::Option<ApiShieldOldValidationDefaultMitigationActionPatchInner>;
        fn deref(
            &self,
        ) -> &::std::option::Option<ApiShieldOldValidationDefaultMitigationActionPatchInner>
        {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldOldValidationDefaultMitigationActionPatch>
        for ::std::option::Option<ApiShieldOldValidationDefaultMitigationActionPatchInner>
    {
        fn from(value: ApiShieldOldValidationDefaultMitigationActionPatch) -> Self {
            value.0
        }
    }

    ///Flag whether schema is enabled for validation.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Flag whether schema is enabled for validation.",
    ///  "type": "boolean",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldOldValidationEnabled(pub bool);

    impl ::std::ops::Deref for ApiShieldOldValidationEnabled {
        type Target = bool;
        fn deref(&self) -> &bool {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldOldValidationEnabled> for bool {
        fn from(value: ApiShieldOldValidationEnabled) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<bool> for ApiShieldOldValidationEnabled {
        fn from(value: bool) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldOldValidationEnabled {
        type Err = <bool as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldOldValidationEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldOldValidationEnabled {
        type Error = <bool as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldOldValidationEnabled {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///When set, this overrides both zone level and operation level mitigation
    /// actions.
    ///
    ///  - `none` will skip running schema validation entirely for the request
    ///  - `null` indicates that no override is in place
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When set, this overrides both zone level and operation
    /// level mitigation actions.\n\n  - `none` will skip running schema
    /// validation entirely for the request\n  - `null` indicates that no
    /// override is in place\n",
    ///  "examples": [
    ///    "disable_override"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "enum": [
    ///    "none",
    ///    null
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldOldValidationOverrideMitigationAction(
        pub ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionInner>,
    );

    impl ::std::ops::Deref for ApiShieldOldValidationOverrideMitigationAction {
        type Target = ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionInner>;
        fn deref(
            &self,
        ) -> &::std::option::Option<ApiShieldOldValidationOverrideMitigationActionInner> {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldOldValidationOverrideMitigationAction>
        for ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionInner>
    {
        fn from(value: ApiShieldOldValidationOverrideMitigationAction) -> Self {
            value.0
        }
    }

    ///When set, this overrides both zone level and operation level mitigation
    /// actions.
    ///
    ///  - `none` will skip running schema validation entirely for the request
    ///
    ///To clear any override, use the special value `disable_override`
    ///
    ///`null` will have no effect.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When set, this overrides both zone level and operation
    /// level mitigation actions.\n\n  - `none` will skip running schema
    /// validation entirely for the request\n\nTo clear any override, use the
    /// special value `disable_override`\n\n`null` will have no effect.\n",
    ///  "examples": [
    ///    "none"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "enum": [
    ///    "none",
    ///    "disable_override",
    ///    null
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldOldValidationOverrideMitigationActionPatch(
        pub ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionPatchInner>,
    );

    impl ::std::ops::Deref for ApiShieldOldValidationOverrideMitigationActionPatch {
        type Target =
            ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionPatchInner>;
        fn deref(
            &self,
        ) -> &::std::option::Option<ApiShieldOldValidationOverrideMitigationActionPatchInner>
        {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldOldValidationOverrideMitigationActionPatch>
        for ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionPatchInner>
    {
        fn from(value: ApiShieldOldValidationOverrideMitigationActionPatch) -> Self {
            value.0
        }
    }

    ///When set, this overrides both zone level and operation level mitigation
    /// actions.
    ///
    ///  - `none` will skip running schema validation entirely for the request
    ///  - `null` indicates that no override is in place
    ///
    ///To clear any override, use the special value `disable_override` or
    /// `null`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "When set, this overrides both zone level and operation
    /// level mitigation actions.\n\n  - `none` will skip running schema
    /// validation entirely for the request\n  - `null` indicates that no
    /// override is in place\n\nTo clear any override, use the special value
    /// `disable_override` or `null`\n",
    ///  "examples": [
    ///    "none"
    ///  ],
    ///  "type": [
    ///    "string",
    ///    "null"
    ///  ],
    ///  "enum": [
    ///    "none",
    ///    "disable_override",
    ///    null
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldOldValidationOverrideMitigationActionWrite(
        pub ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionWriteInner>,
    );

    impl ::std::ops::Deref for ApiShieldOldValidationOverrideMitigationActionWrite {
        type Target =
            ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionWriteInner>;
        fn deref(
            &self,
        ) -> &::std::option::Option<ApiShieldOldValidationOverrideMitigationActionWriteInner>
        {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldOldValidationOverrideMitigationActionWrite>
        for ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionWriteInner>
    {
        fn from(value: ApiShieldOldValidationOverrideMitigationActionWrite) -> Self {
            value.0
        }
    }

    ///`ApiShieldOldZoneSchemaValidationSettings`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "validation_default_mitigation_action": {
    ///      "$ref":
    /// "#/components/schemas/
    /// api-shield_old_validation_default_mitigation_action"
    ///    },
    ///    "validation_override_mitigation_action": {
    ///      "$ref":
    /// "#/components/schemas/
    /// api-shield_old_validation_override_mitigation_action"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldZoneSchemaValidationSettings {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_default_mitigation_action:
            ::std::option::Option<ApiShieldOldValidationDefaultMitigationAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_override_mitigation_action:
            ::std::option::Option<ApiShieldOldValidationOverrideMitigationAction>,
    }

    impl ::std::default::Default for ApiShieldOldZoneSchemaValidationSettings {
        fn default() -> Self {
            Self {
                validation_default_mitigation_action: Default::default(),
                validation_override_mitigation_action: Default::default(),
            }
        }
    }

    impl ApiShieldOldZoneSchemaValidationSettings {
        pub fn builder() -> crate::api::builder::ApiShieldOldZoneSchemaValidationSettings {
            Default::default()
        }
    }

    ///`ApiShieldOldZoneSchemaValidationSettingsPatch`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "validation_default_mitigation_action": {
    ///      "$ref":
    /// "#/components/schemas/
    /// api-shield_old_validation_default_mitigation_action_patch"
    ///    },
    ///    "validation_override_mitigation_action": {
    ///      "$ref":
    /// "#/components/schemas/
    /// api-shield_old_validation_override_mitigation_action_patch"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldZoneSchemaValidationSettingsPatch {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_default_mitigation_action:
            ::std::option::Option<ApiShieldOldValidationDefaultMitigationActionPatch>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_override_mitigation_action:
            ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionPatch>,
    }

    impl ::std::default::Default for ApiShieldOldZoneSchemaValidationSettingsPatch {
        fn default() -> Self {
            Self {
                validation_default_mitigation_action: Default::default(),
                validation_override_mitigation_action: Default::default(),
            }
        }
    }

    impl ApiShieldOldZoneSchemaValidationSettingsPatch {
        pub fn builder() -> crate::api::builder::ApiShieldOldZoneSchemaValidationSettingsPatch {
            Default::default()
        }
    }

    ///`ApiShieldOldZoneSchemaValidationSettingsPut`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "validation_default_mitigation_action"
    ///  ],
    ///  "properties": {
    ///    "validation_default_mitigation_action": {
    ///      "$ref":
    /// "#/components/schemas/
    /// api-shield_old_validation_default_mitigation_action"
    ///    },
    ///    "validation_override_mitigation_action": {
    ///      "$ref":
    /// "#/components/schemas/
    /// api-shield_old_validation_override_mitigation_action_write"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOldZoneSchemaValidationSettingsPut {
        pub validation_default_mitigation_action: ApiShieldOldValidationDefaultMitigationAction,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_override_mitigation_action:
            ::std::option::Option<ApiShieldOldValidationOverrideMitigationActionWrite>,
    }

    impl ApiShieldOldZoneSchemaValidationSettingsPut {
        pub fn builder() -> crate::api::builder::ApiShieldOldZoneSchemaValidationSettingsPut {
            Default::default()
        }
    }

    ///A OpenAPI 3.0.0 compliant schema.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A OpenAPI 3.0.0 compliant schema.",
    ///  "examples": [
    ///    {
    ///      "info": {
    ///        "title": "OpenAPI JSON schema for www.example.com",
    ///        "version": "1.0"
    ///      },
    ///      "openapi": "3.0.0",
    ///      "paths": {
    ///        "... Further paths ...": {},
    ///        "/api/v1/users/{var1}": {
    ///          "get": {
    ///            "parameters": [
    ///              {
    ///                "in": "path",
    ///                "name": "var1",
    ///                "required": true,
    ///                "schema": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        }
    ///      },
    ///      "servers": [
    ///        {
    ///          "url": "www.example.com"
    ///        }
    ///      ]
    ///    }
    ///  ],
    ///  "type": "object"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldOpenapi(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);

    impl ::std::ops::Deref for ApiShieldOpenapi {
        type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
        fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldOpenapi>
        for ::serde_json::Map<::std::string::String, ::serde_json::Value>
    {
        fn from(value: ApiShieldOpenapi) -> Self {
            value.0
        }
    }

    ///A OpenAPI 3.0.0 compliant schema.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A OpenAPI 3.0.0 compliant schema.",
    ///  "examples": [
    ///    {
    ///      "info": {
    ///        "title": "OpenAPI JSON schema for www.example.com",
    ///        "version": "1.0"
    ///      },
    ///      "openapi": "3.0.0",
    ///      "paths": {
    ///        "... Further paths ...": {},
    ///        "/api/v1/users/{var1}": {
    ///          "get": {
    ///            "parameters": [
    ///              {
    ///                "in": "path",
    ///                "name": "var1",
    ///                "required": true,
    ///                "schema": {
    ///                  "type": "string"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        }
    ///      },
    ///      "servers": [
    ///        {
    ///          "url": "www.example.com"
    ///        }
    ///      ]
    ///    }
    ///  ],
    ///  "type": "object"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldOpenapiWithThresholds(
        pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    );

    impl ::std::ops::Deref for ApiShieldOpenapiWithThresholds {
        type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
        fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldOpenapiWithThresholds>
        for ::serde_json::Map<::std::string::String, ::serde_json::Value>
    {
        fn from(value: ApiShieldOpenapiWithThresholds) -> Self {
            value.0
        }
    }

    ///`ApiShieldOperation`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_standard_operation"
    ///    },
    ///    {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "properties": {
    ///        "features": {
    ///          "$ref": "#/components/schemas/api-shield_operation_features"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperation {
        pub endpoint: ApiShieldEndpoint,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub features: ::std::option::Option<ApiShieldOperationFeatures>,
        pub host: ApiShieldHost,
        pub last_updated: ApiShieldSchemasTimestamp,
        pub method: ApiShieldMethod,
        pub operation_id: ApiShieldSchemasUuid,
    }

    impl ApiShieldOperation {
        pub fn builder() -> crate::api::builder::ApiShieldOperation {
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatureApiRouting`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "examples": [
    ///    {
    ///      "api_routing": {
    ///        "last_updated": "2014-01-01T05:20:00.12345Z",
    ///        "route": "https://api.example.com/api/service"
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "properties": {
    ///    "api_routing": {
    ///      "description": "API Routing settings on endpoint.",
    ///      "type": "object",
    ///      "properties": {
    ///        "last_updated": {
    ///          "$ref": "#/components/schemas/api-shield_timestamp"
    ///        },
    ///        "route": {
    ///          "description": "Target route.",
    ///          "examples": [
    ///            "https://api.example.com/api/service"
    ///          ],
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureApiRouting {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub api_routing: ::std::option::Option<ApiShieldOperationFeatureApiRoutingApiRouting>,
    }

    impl ::std::default::Default for ApiShieldOperationFeatureApiRouting {
        fn default() -> Self {
            Self {
                api_routing: Default::default(),
            }
        }
    }

    impl ApiShieldOperationFeatureApiRouting {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureApiRouting {
            Default::default()
        }
    }

    ///API Routing settings on endpoint.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "API Routing settings on endpoint.",
    ///  "type": "object",
    ///  "properties": {
    ///    "last_updated": {
    ///      "$ref": "#/components/schemas/api-shield_timestamp"
    ///    },
    ///    "route": {
    ///      "description": "Target route.",
    ///      "examples": [
    ///        "https://api.example.com/api/service"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureApiRoutingApiRouting {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub last_updated: ::std::option::Option<ApiShieldTimestamp>,
        ///Target route.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub route: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for ApiShieldOperationFeatureApiRoutingApiRouting {
        fn default() -> Self {
            Self {
                last_updated: Default::default(),
                route: Default::default(),
            }
        }
    }

    impl ApiShieldOperationFeatureApiRoutingApiRouting {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureApiRoutingApiRouting {
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatureConfidenceIntervals`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "examples": [
    ///    {
    ///      "confidence_intervals": {
    ///        "last_updated": "2014-01-01T05:20:00.12345Z",
    ///        "suggested_threshold": {
    ///          "confidence_intervals": {
    ///            "p90": {
    ///              "lower": 23.1,
    ///              "upper": 23.9
    ///            },
    ///            "p95": {
    ///              "lower": 22,
    ///              "upper": 24.1
    ///            },
    ///            "p99": {
    ///              "lower": 20.2,
    ///              "upper": 30
    ///            }
    ///          },
    ///          "mean": 23.5
    ///        }
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "properties": {
    ///    "confidence_intervals": {
    ///      "type": "object",
    ///      "properties": {
    ///        "last_updated": {
    ///          "$ref": "#/components/schemas/api-shield_timestamp"
    ///        },
    ///        "suggested_threshold": {
    ///          "type": "object",
    ///          "properties": {
    ///            "confidence_intervals": {
    ///              "type": "object",
    ///              "properties": {
    ///                "p90": {
    ///                  "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///                },
    ///                "p95": {
    ///                  "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///                },
    ///                "p99": {
    ///                  "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///                }
    ///              }
    ///            },
    ///            "mean": {
    ///              "description": "Suggested threshold.",
    ///              "examples": [
    ///                25.5
    ///              ],
    ///              "type": "number",
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureConfidenceIntervals {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub confidence_intervals:
            ::std::option::Option<ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervals>,
    }

    impl ::std::default::Default for ApiShieldOperationFeatureConfidenceIntervals {
        fn default() -> Self {
            Self {
                confidence_intervals: Default::default(),
            }
        }
    }

    impl ApiShieldOperationFeatureConfidenceIntervals {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureConfidenceIntervals {
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervals`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "last_updated": {
    ///      "$ref": "#/components/schemas/api-shield_timestamp"
    ///    },
    ///    "suggested_threshold": {
    ///      "type": "object",
    ///      "properties": {
    ///        "confidence_intervals": {
    ///          "type": "object",
    ///          "properties": {
    ///            "p90": {
    ///              "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///            },
    ///            "p95": {
    ///              "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///            },
    ///            "p99": {
    ///              "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///            }
    ///          }
    ///        },
    ///        "mean": {
    ///          "description": "Suggested threshold.",
    ///          "examples": [
    ///            25.5
    ///          ],
    ///          "type": "number",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervals {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub last_updated: ::std::option::Option<ApiShieldTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub suggested_threshold: ::std::option::Option<
            ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThreshold,
        >,
    }

    impl ::std::default::Default for ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervals {
        fn default() -> Self {
            Self {
                last_updated: Default::default(),
                suggested_threshold: Default::default(),
            }
        }
    }

    impl ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervals {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervals
        {
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThreshold`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "confidence_intervals": {
    ///      "type": "object",
    ///      "properties": {
    ///        "p90": {
    ///          "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///        },
    ///        "p95": {
    ///          "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///        },
    ///        "p99": {
    ///          "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///        }
    ///      }
    ///    },
    ///    "mean": {
    ///      "description": "Suggested threshold.",
    ///      "examples": [
    ///        25.5
    ///      ],
    ///      "type": "number",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThreshold { # [serde (default , skip_serializing_if = "::std::option::Option::is_none")] pub confidence_intervals : :: std :: option :: Option < ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThresholdConfidenceIntervals > , # [serde (default , skip_serializing_if = "::std::option::Option::is_none")] pub mean : :: std :: option :: Option < f64 > , }

    impl ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThreshold {
        pub fn builder () -> builder :: ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThreshold{
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThresholdConfidenceIntervals`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "p90": {
    ///      "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///    },
    ///    "p95": {
    ///      "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///    },
    ///    "p99": {
    ///      "$ref":
    /// "#/components/schemas/api-shield_confidence_intervals_bounds"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThresholdConfidenceIntervals
    {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub p90: ::std::option::Option<ApiShieldConfidenceIntervalsBounds>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub p95: ::std::option::Option<ApiShieldConfidenceIntervalsBounds>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub p99: ::std::option::Option<ApiShieldConfidenceIntervalsBounds>,
    }

    impl :: std :: default :: Default for ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThresholdConfidenceIntervals { fn default () -> Self { Self { p90 : Default :: default () , p95 : Default :: default () , p99 : Default :: default () , } } }

    impl ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThresholdConfidenceIntervals { pub fn builder () -> builder :: ApiShieldOperationFeatureConfidenceIntervalsConfidenceIntervalsSuggestedThresholdConfidenceIntervals { Default :: default () } }

    ///`ApiShieldOperationFeatureParameterSchemas`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "type": "object",
    ///  "required": [
    ///    "last_updated",
    ///    "parameter_schemas"
    ///  ],
    ///  "properties": {
    ///    "parameter_schemas": {
    ///      "type": "object",
    ///      "properties": {
    ///        "last_updated": {
    ///          "$ref": "#/components/schemas/api-shield_timestamp"
    ///        },
    ///        "parameter_schemas": {
    ///          "$ref":
    /// "#/components/schemas/api-shield_parameter_schemas_definition"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureParameterSchemas {
        pub last_updated: ::serde_json::Value,
        pub parameter_schemas: ApiShieldOperationFeatureParameterSchemasParameterSchemas,
    }

    impl ApiShieldOperationFeatureParameterSchemas {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureParameterSchemas {
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatureParameterSchemasParameterSchemas`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "last_updated": {
    ///      "$ref": "#/components/schemas/api-shield_timestamp"
    ///    },
    ///    "parameter_schemas": {
    ///      "$ref":
    /// "#/components/schemas/api-shield_parameter_schemas_definition"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureParameterSchemasParameterSchemas {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub last_updated: ::std::option::Option<ApiShieldTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub parameter_schemas: ::std::option::Option<ApiShieldParameterSchemasDefinition>,
    }

    impl ::std::default::Default for ApiShieldOperationFeatureParameterSchemasParameterSchemas {
        fn default() -> Self {
            Self {
                last_updated: Default::default(),
                parameter_schemas: Default::default(),
            }
        }
    }

    impl ApiShieldOperationFeatureParameterSchemasParameterSchemas {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureParameterSchemasParameterSchemas {
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatureSchemaInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "type": "object",
    ///  "properties": {
    ///    "schema_info": {
    ///      "type": "object",
    ///      "properties": {
    ///        "active_schema": {
    ///          "description": "Schema active on endpoint.",
    ///          "type": "object",
    ///          "properties": {
    ///            "created_at": {
    ///              "$ref": "#/components/schemas/api-shield_timestamp"
    ///            },
    ///            "id": {
    ///              "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///            },
    ///            "is_learned": {
    ///              "description": "True if schema is Cloudflare-provided.",
    ///              "examples": [
    ///                true
    ///              ],
    ///              "type": "boolean",
    ///              "x-auditable": true
    ///            },
    ///            "name": {
    ///              "description": "Schema file name.",
    ///              "examples": [
    ///                
    /// "api-endpoints-8694824bf5c04d019edcbf399c03c103-api-discovery.example.
    /// com-thresholds.json"
    ///              ],
    ///              "type": "string",
    ///              "x-auditable": true
    ///            }
    ///          }
    ///        },
    ///        "learned_available": {
    ///          "description": "True if a Cloudflare-provided learned schema is
    /// available for this endpoint.",
    ///          "examples": [
    ///            true
    ///          ],
    ///          "type": "boolean",
    ///          "x-auditable": true
    ///        },
    ///        "mitigation_action": {
    ///          "description": "Action taken on requests failing validation.",
    ///          "examples": [
    ///            "block"
    ///          ],
    ///          "type": [
    ///            "string",
    ///            "null"
    ///          ],
    ///          "enum": [
    ///            "none",
    ///            "log",
    ///            "block"
    ///          ],
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureSchemaInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub schema_info: ::std::option::Option<ApiShieldOperationFeatureSchemaInfoSchemaInfo>,
    }

    impl ::std::default::Default for ApiShieldOperationFeatureSchemaInfo {
        fn default() -> Self {
            Self {
                schema_info: Default::default(),
            }
        }
    }

    impl ApiShieldOperationFeatureSchemaInfo {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureSchemaInfo {
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatureSchemaInfoSchemaInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "active_schema": {
    ///      "description": "Schema active on endpoint.",
    ///      "type": "object",
    ///      "properties": {
    ///        "created_at": {
    ///          "$ref": "#/components/schemas/api-shield_timestamp"
    ///        },
    ///        "id": {
    ///          "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///        },
    ///        "is_learned": {
    ///          "description": "True if schema is Cloudflare-provided.",
    ///          "examples": [
    ///            true
    ///          ],
    ///          "type": "boolean",
    ///          "x-auditable": true
    ///        },
    ///        "name": {
    ///          "description": "Schema file name.",
    ///          "examples": [
    ///            
    /// "api-endpoints-8694824bf5c04d019edcbf399c03c103-api-discovery.example.
    /// com-thresholds.json"
    ///          ],
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    },
    ///    "learned_available": {
    ///      "description": "True if a Cloudflare-provided learned schema is
    /// available for this endpoint.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "mitigation_action": {
    ///      "description": "Action taken on requests failing validation.",
    ///      "examples": [
    ///        "block"
    ///      ],
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        "none",
    ///        "log",
    ///        "block"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureSchemaInfoSchemaInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub active_schema:
            ::std::option::Option<ApiShieldOperationFeatureSchemaInfoSchemaInfoActiveSchema>,
        ///True if a Cloudflare-provided learned schema is available for this
        /// endpoint.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub learned_available: ::std::option::Option<bool>,
        ///Action taken on requests failing validation.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mitigation_action:
            ::std::option::Option<ApiShieldOperationFeatureSchemaInfoSchemaInfoMitigationAction>,
    }

    impl ::std::default::Default for ApiShieldOperationFeatureSchemaInfoSchemaInfo {
        fn default() -> Self {
            Self {
                active_schema: Default::default(),
                learned_available: Default::default(),
                mitigation_action: Default::default(),
            }
        }
    }

    impl ApiShieldOperationFeatureSchemaInfoSchemaInfo {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureSchemaInfoSchemaInfo {
            Default::default()
        }
    }

    ///Schema active on endpoint.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Schema active on endpoint.",
    ///  "type": "object",
    ///  "properties": {
    ///    "created_at": {
    ///      "$ref": "#/components/schemas/api-shield_timestamp"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///    },
    ///    "is_learned": {
    ///      "description": "True if schema is Cloudflare-provided.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "name": {
    ///      "description": "Schema file name.",
    ///      "examples": [
    ///        "api-endpoints-8694824bf5c04d019edcbf399c03c103-api-discovery.
    /// example.com-thresholds.json"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureSchemaInfoSchemaInfoActiveSchema {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_at: ::std::option::Option<ApiShieldTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<ApiShieldSchemasUuid>,
        ///True if schema is Cloudflare-provided.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_learned: ::std::option::Option<bool>,
        ///Schema file name.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for ApiShieldOperationFeatureSchemaInfoSchemaInfoActiveSchema {
        fn default() -> Self {
            Self {
                created_at: Default::default(),
                id: Default::default(),
                is_learned: Default::default(),
                name: Default::default(),
            }
        }
    }

    impl ApiShieldOperationFeatureSchemaInfoSchemaInfoActiveSchema {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureSchemaInfoSchemaInfoActiveSchema {
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatureThresholds`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "type": "object",
    ///  "required": [
    ///    "auth_id_tokens",
    ///    "data_points",
    ///    "last_updated",
    ///    "p50",
    ///    "p90",
    ///    "p99",
    ///    "period_seconds",
    ///    "requests",
    ///    "suggested_threshold"
    ///  ],
    ///  "properties": {
    ///    "thresholds": {
    ///      "type": "object",
    ///      "properties": {
    ///        "auth_id_tokens": {
    ///          "$ref": "#/components/schemas/api-shield_auth_id_tokens"
    ///        },
    ///        "data_points": {
    ///          "$ref": "#/components/schemas/api-shield_data_points"
    ///        },
    ///        "last_updated": {
    ///          "$ref": "#/components/schemas/api-shield_timestamp"
    ///        },
    ///        "p50": {
    ///          "$ref": "#/components/schemas/api-shield_p50"
    ///        },
    ///        "p90": {
    ///          "$ref": "#/components/schemas/api-shield_p90"
    ///        },
    ///        "p99": {
    ///          "$ref": "#/components/schemas/api-shield_p99"
    ///        },
    ///        "period_seconds": {
    ///          "$ref": "#/components/schemas/api-shield_period_seconds"
    ///        },
    ///        "requests": {
    ///          "$ref": "#/components/schemas/api-shield_requests"
    ///        },
    ///        "suggested_threshold": {
    ///          "$ref": "#/components/schemas/api-shield_suggested_threshold"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureThresholds {
        pub auth_id_tokens: ::serde_json::Value,
        pub data_points: ::serde_json::Value,
        pub last_updated: ::serde_json::Value,
        pub p50: ::serde_json::Value,
        pub p90: ::serde_json::Value,
        pub p99: ::serde_json::Value,
        pub period_seconds: ::serde_json::Value,
        pub requests: ::serde_json::Value,
        pub suggested_threshold: ::serde_json::Value,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub thresholds: ::std::option::Option<ApiShieldOperationFeatureThresholdsThresholds>,
    }

    impl ApiShieldOperationFeatureThresholds {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureThresholds {
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatureThresholdsThresholds`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "auth_id_tokens": {
    ///      "$ref": "#/components/schemas/api-shield_auth_id_tokens"
    ///    },
    ///    "data_points": {
    ///      "$ref": "#/components/schemas/api-shield_data_points"
    ///    },
    ///    "last_updated": {
    ///      "$ref": "#/components/schemas/api-shield_timestamp"
    ///    },
    ///    "p50": {
    ///      "$ref": "#/components/schemas/api-shield_p50"
    ///    },
    ///    "p90": {
    ///      "$ref": "#/components/schemas/api-shield_p90"
    ///    },
    ///    "p99": {
    ///      "$ref": "#/components/schemas/api-shield_p99"
    ///    },
    ///    "period_seconds": {
    ///      "$ref": "#/components/schemas/api-shield_period_seconds"
    ///    },
    ///    "requests": {
    ///      "$ref": "#/components/schemas/api-shield_requests"
    ///    },
    ///    "suggested_threshold": {
    ///      "$ref": "#/components/schemas/api-shield_suggested_threshold"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatureThresholdsThresholds {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub auth_id_tokens: ::std::option::Option<ApiShieldAuthIdTokens>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data_points: ::std::option::Option<ApiShieldDataPoints>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub last_updated: ::std::option::Option<ApiShieldTimestamp>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub p50: ::std::option::Option<ApiShieldP50>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub p90: ::std::option::Option<ApiShieldP90>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub p99: ::std::option::Option<ApiShieldP99>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub period_seconds: ::std::option::Option<ApiShieldPeriodSeconds>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub requests: ::std::option::Option<ApiShieldRequests>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub suggested_threshold: ::std::option::Option<ApiShieldSuggestedThreshold>,
    }

    impl ::std::default::Default for ApiShieldOperationFeatureThresholdsThresholds {
        fn default() -> Self {
            Self {
                auth_id_tokens: Default::default(),
                data_points: Default::default(),
                last_updated: Default::default(),
                p50: Default::default(),
                p90: Default::default(),
                p99: Default::default(),
                period_seconds: Default::default(),
                requests: Default::default(),
                suggested_threshold: Default::default(),
            }
        }
    }

    impl ApiShieldOperationFeatureThresholdsThresholds {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatureThresholdsThresholds {
            Default::default()
        }
    }

    ///`ApiShieldOperationFeatures`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "type": "object",
    ///  "anyOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_operation_feature_thresholds"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_operation_feature_parameter_schemas"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_operation_feature_api_routing"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_operation_feature_confidence_intervals"
    ///    },
    ///    {
    ///      "$ref":
    /// "#/components/schemas/api-shield_operation_feature_schema_info"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldOperationFeatures {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<ApiShieldOperationFeatureThresholds>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<ApiShieldOperationFeatureParameterSchemas>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_2: ::std::option::Option<ApiShieldOperationFeatureApiRouting>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_3: ::std::option::Option<ApiShieldOperationFeatureConfidenceIntervals>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_4: ::std::option::Option<ApiShieldOperationFeatureSchemaInfo>,
    }

    impl ::std::default::Default for ApiShieldOperationFeatures {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
                subtype_2: Default::default(),
                subtype_3: Default::default(),
                subtype_4: Default::default(),
            }
        }
    }

    impl ApiShieldOperationFeatures {
        pub fn builder() -> crate::api::builder::ApiShieldOperationFeatures {
            Default::default()
        }
    }

    ///The p50 quantile of requests (in period_seconds).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The p50 quantile of requests (in period_seconds).",
    ///  "readOnly": true,
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldP50(pub i64);

    impl ::std::ops::Deref for ApiShieldP50 {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldP50> for i64 {
        fn from(value: ApiShieldP50) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ApiShieldP50 {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldP50 {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldP50 {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldP50 {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldP50 {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The p90 quantile of requests (in period_seconds).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The p90 quantile of requests (in period_seconds).",
    ///  "readOnly": true,
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldP90(pub i64);

    impl ::std::ops::Deref for ApiShieldP90 {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldP90> for i64 {
        fn from(value: ApiShieldP90) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ApiShieldP90 {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldP90 {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldP90 {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldP90 {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldP90 {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The p99 quantile of requests (in period_seconds).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The p99 quantile of requests (in period_seconds).",
    ///  "readOnly": true,
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldP99(pub i64);

    impl ::std::ops::Deref for ApiShieldP99 {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldP99> for i64 {
        fn from(value: ApiShieldP99) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ApiShieldP99 {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldP99 {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldP99 {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldP99 {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldP99 {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///An operation schema object containing a response.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An operation schema object containing a response.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    {
    ///      "parameters": [
    ///        {
    ///          "description": "Sufficient requests have been observed for this
    /// parameter to provide high confidence in this parameter schema.",
    ///          "in": "path",
    ///          "name": "var1",
    ///          "required": true,
    ///          "schema": {
    ///            "maximum": 10,
    ///            "minimum": 1,
    ///            "type": "integer"
    ///          }
    ///        }
    ///      ],
    ///      "responses": null
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "properties": {
    ///    "parameters": {
    ///      "description": "An array containing the learned parameter
    /// schemas.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        [
    ///          {
    ///            "description": "Sufficient requests have been observed for this parameter to provide high confidence in this parameter schema.",
    ///            "in": "path",
    ///            "name": "var1",
    ///            "required": true,
    ///            "schema": {
    ///              "maximum": 10,
    ///              "minimum": 1,
    ///              "type": "integer"
    ///            }
    ///          }
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object"
    ///      }
    ///    },
    ///    "responses": {
    ///      "description": "An empty response object. This field is required to
    /// yield a valid operation schema.",
    ///      "readOnly": true,
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldParameterSchemasDefinition {
        ///An array containing the learned parameter schemas.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub parameters:
            ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        ///An empty response object. This field is required to yield a valid
        /// operation schema.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub responses:
            ::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
    }

    impl ::std::default::Default for ApiShieldParameterSchemasDefinition {
        fn default() -> Self {
            Self {
                parameters: Default::default(),
                responses: Default::default(),
            }
        }
    }

    impl ApiShieldParameterSchemasDefinition {
        pub fn builder() -> crate::api::builder::ApiShieldParameterSchemasDefinition {
            Default::default()
        }
    }

    ///`ApiShieldPatchDiscoveriesResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "$ref":
    /// "#/components/schemas/api-shield_api_discovery_patch_multiple_request"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldPatchDiscoveriesResponse {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        pub result: ApiShieldApiDiscoveryPatchMultipleRequest,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldPatchDiscoveriesResponse {
        pub fn builder() -> crate::api::builder::ApiShieldPatchDiscoveriesResponse {
            Default::default()
        }
    }

    ///`ApiShieldPatchDiscoveryResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "state": {
    ///              "$ref":
    /// "#/components/schemas/api-shield_api_discovery_state"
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
    pub struct ApiShieldPatchDiscoveryResponse {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        pub result: ApiShieldPatchDiscoveryResponseResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldPatchDiscoveryResponse {
        pub fn builder() -> crate::api::builder::ApiShieldPatchDiscoveryResponse {
            Default::default()
        }
    }

    ///`ApiShieldPatchDiscoveryResponseResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "state": {
    ///      "$ref": "#/components/schemas/api-shield_api_discovery_state"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldPatchDiscoveryResponseResult {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub state: ::std::option::Option<ApiShieldApiDiscoveryState>,
    }

    impl ::std::default::Default for ApiShieldPatchDiscoveryResponseResult {
        fn default() -> Self {
            Self {
                state: Default::default(),
            }
        }
    }

    impl ApiShieldPatchDiscoveryResponseResult {
        pub fn builder() -> crate::api::builder::ApiShieldPatchDiscoveryResponseResult {
            Default::default()
        }
    }

    ///Operation ID to per operation setting mapping
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Operation ID to per operation setting mapping",
    ///  "examples": [
    ///    {
    ///      "3818d821-5901-4147-a474-f5f5aec1d54e": {
    ///        "mitigation_action": "log"
    ///      },
    ///      "b17c8043-99a0-4202-b7d9-8f7cdbee02cd": {
    ///        "mitigation_action": "block"
    ///      }
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "additionalProperties": {
    ///    "$ref": "#/components/schemas/api-shield_per_operation_setting"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldPerOperationBulkSettings(
        pub ::std::collections::HashMap<::std::string::String, ApiShieldPerOperationSetting>,
    );

    impl ::std::ops::Deref for ApiShieldPerOperationBulkSettings {
        type Target =
            ::std::collections::HashMap<::std::string::String, ApiShieldPerOperationSetting>;
        fn deref(
            &self,
        ) -> &::std::collections::HashMap<::std::string::String, ApiShieldPerOperationSetting>
        {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldPerOperationBulkSettings>
        for ::std::collections::HashMap<::std::string::String, ApiShieldPerOperationSetting>
    {
        fn from(value: ApiShieldPerOperationBulkSettings) -> Self {
            value.0
        }
    }

    ///`ApiShieldPerOperationSetting`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "mitigation_action",
    ///    "operation_id"
    ///  ],
    ///  "properties": {
    ///    "mitigation_action": {
    ///      "description": "When set, this applies a mitigation action to this
    /// operation which supersedes a global schema validation setting just for
    /// this operation\n\n  - `\"log\"` - log request when request does not
    /// conform to schema for this operation\n  - `\"block\"` - deny access to
    /// the site when request does not conform to schema for this operation\n  -
    /// `\"none\"` - will skip mitigation for this operation\n",
    ///      "examples": [
    ///        "block"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "log",
    ///        "block",
    ///        "none"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "operation_id": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldPerOperationSetting {
        ///When set, this applies a mitigation action to this operation which
        /// supersedes a global schema validation setting just for this
        /// operation
        ///
        ///  - `"log"` - log request when request does not conform to schema for
        ///    this operation
        ///  - `"block"` - deny access to the site when request does not conform
        ///    to schema for this operation
        ///  - `"none"` - will skip mitigation for this operation
        pub mitigation_action: ApiShieldPerOperationSettingMitigationAction,
        pub operation_id: ApiShieldSchemasUuid,
    }

    impl ApiShieldPerOperationSetting {
        pub fn builder() -> crate::api::builder::ApiShieldPerOperationSetting {
            Default::default()
        }
    }

    ///`ApiShieldPerOperationSettingChangeBase`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "mitigation_action": {
    ///      "description": "When set, this applies a mitigation action to this
    /// operation\n\n  - `\"log\"` - log request when request does not conform
    /// to schema for this operation\n  - `\"block\"` - deny access to the site
    /// when request does not conform to schema for this operation\n  -
    /// `\"none\"` - will skip mitigation for this operation\n  - `null` -
    /// clears any mitigation action\n",
    ///      "examples": [
    ///        "block"
    ///      ],
    ///      "type": [
    ///        "string",
    ///        "null"
    ///      ],
    ///      "enum": [
    ///        "log",
    ///        "block",
    ///        "none",
    ///        null
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldPerOperationSettingChangeBase {
        ///When set, this applies a mitigation action to this operation
        ///
        ///  - `"log"` - log request when request does not conform to schema for
        ///    this operation
        ///  - `"block"` - deny access to the site when request does not conform
        ///    to schema for this operation
        ///  - `"none"` - will skip mitigation for this operation
        ///  - `null` - clears any mitigation action
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mitigation_action:
            ::std::option::Option<ApiShieldPerOperationSettingChangeBaseMitigationAction>,
    }

    impl ::std::default::Default for ApiShieldPerOperationSettingChangeBase {
        fn default() -> Self {
            Self {
                mitigation_action: Default::default(),
            }
        }
    }

    impl ApiShieldPerOperationSettingChangeBase {
        pub fn builder() -> crate::api::builder::ApiShieldPerOperationSettingChangeBase {
            Default::default()
        }
    }

    ///The period over which this threshold is suggested.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The period over which this threshold is suggested.",
    ///  "readOnly": true,
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldPeriodSeconds(pub i64);

    impl ::std::ops::Deref for ApiShieldPeriodSeconds {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldPeriodSeconds> for i64 {
        fn from(value: ApiShieldPeriodSeconds) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ApiShieldPeriodSeconds {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldPeriodSeconds {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldPeriodSeconds {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldPeriodSeconds {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldPeriodSeconds {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Update rule order among zone rules.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Update rule order among zone rules.",
    ///  "writeOnly": true,
    ///  "type": "object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_index"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_before"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_after"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ApiShieldPosition {
        Index(ApiShieldIndex),
        Before(ApiShieldBefore),
        After(ApiShieldAfter),
    }

    impl ::std::convert::From<ApiShieldIndex> for ApiShieldPosition {
        fn from(value: ApiShieldIndex) -> Self {
            Self::Index(value)
        }
    }

    impl ::std::convert::From<ApiShieldBefore> for ApiShieldPosition {
        fn from(value: ApiShieldBefore) -> Self {
            Self::Before(value)
        }
    }

    impl ::std::convert::From<ApiShieldAfter> for ApiShieldPosition {
        fn from(value: ApiShieldAfter) -> Self {
            Self::After(value)
        }
    }

    ///A schema used in schema validation
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A schema used in schema validation",
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "kind",
    ///    "name",
    ///    "schema_id",
    ///    "source"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///    },
    ///    "kind": {
    ///      "description": "The kind of the schema",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "openapi_v3"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "openapi_v3"
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "name": {
    ///      "description": "A human-readable name for the schema",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "petstore schema"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "schema_id": {
    ///      "type": "string",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///        },
    ///        {
    ///          "description": "A unique identifier of this schema",
    ///          "readOnly": true,
    ///          "type": "string",
    ///          "format": "uuid"
    ///        }
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "source": {
    ///      "description": "The raw schema, e.g., the OpenAPI schema, either as
    /// JSON or YAML",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "<schema file contents>"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "validation_enabled": {
    ///      "description": "An indicator if this schema is enabled",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldPublicSchema {
        pub created_at: ApiShieldSchemasTimestamp,
        ///The kind of the schema
        pub kind: ApiShieldPublicSchemaKind,
        ///A human-readable name for the schema
        pub name: ::std::string::String,
        pub schema_id: ::uuid::Uuid,
        ///The raw schema, e.g., the OpenAPI schema, either as JSON or YAML
        pub source: ::std::string::String,
        ///An indicator if this schema is enabled
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_enabled: ::std::option::Option<bool>,
    }

    impl ApiShieldPublicSchema {
        pub fn builder() -> crate::api::builder::ApiShieldPublicSchema {
            Default::default()
        }
    }

    ///`ApiShieldPublicSchemaSuccessResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/api-shield_public_schema"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldPublicSchemaSuccessResult {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        pub result: ApiShieldPublicSchema,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldPublicSchemaSuccessResult {
        pub fn builder() -> crate::api::builder::ApiShieldPublicSchemaSuccessResult {
            Default::default()
        }
    }

    ///`ApiShieldRequestExpressionTemplatesFallthrough`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "hosts"
    ///  ],
    ///  "properties": {
    ///    "hosts": {
    ///      "description": "List of hosts to be targeted in the expression",
    ///      "examples": [
    ///        [
    ///          "{zone}.domain1.tld",
    ///          "domain2.tld"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "x-auditable": true
    ///      }
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct ApiShieldRequestExpressionTemplatesFallthrough {
        ///List of hosts to be targeted in the expression
        pub hosts: ::std::vec::Vec<::std::string::String>,
    }

    impl ApiShieldRequestExpressionTemplatesFallthrough {
        pub fn builder() -> crate::api::builder::ApiShieldRequestExpressionTemplatesFallthrough {
            Default::default()
        }
    }

    ///The estimated number of requests covered by these calculations.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The estimated number of requests covered by these
    /// calculations.",
    ///  "readOnly": true,
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldRequests(pub i64);

    impl ::std::ops::Deref for ApiShieldRequests {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldRequests> for i64 {
        fn from(value: ApiShieldRequests) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ApiShieldRequests {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldRequests {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldRequests {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldRequests {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldRequests {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ApiShieldResponseExpressionTemplatesFallthrough`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "expression",
    ///    "title"
    ///  ],
    ///  "properties": {
    ///    "expression": {
    ///      "description": "WAF Expression for fallthrough",
    ///      "examples": [
    ///        "(cf.api_gateway.fallthrough_detected)"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "title": {
    ///      "description": "Title for the expression",
    ///      "examples": [
    ///        "Fallthrough Expression for [zone.domain.tld]"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldResponseExpressionTemplatesFallthrough {
        ///WAF Expression for fallthrough
        pub expression: ::std::string::String,
        ///Title for the expression
        pub title: ::std::string::String,
    }

    impl ApiShieldResponseExpressionTemplatesFallthrough {
        pub fn builder() -> crate::api::builder::ApiShieldResponseExpressionTemplatesFallthrough {
            Default::default()
        }
    }

    ///A Token Validation rule that can enforce security policies using JWT
    /// Tokens.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A Token Validation rule that can enforce security
    /// policies using JWT Tokens.",
    ///  "type": "object",
    ///  "required": [
    ///    "action",
    ///    "description",
    ///    "enabled",
    ///    "expression",
    ///    "selector",
    ///    "title"
    ///  ],
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/api-shield_action"
    ///    },
    ///    "created_at": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-description"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/api-shield_enabled"
    ///    },
    ///    "expression": {
    ///      "$ref": "#/components/schemas/api-shield_expression"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///    },
    ///    "last_updated": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///    },
    ///    "selector": {
    ///      "$ref": "#/components/schemas/api-shield_selector"
    ///    },
    ///    "title": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-title"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldRule {
        pub action: ApiShieldAction,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_at: ::std::option::Option<ApiShieldSchemasTimestamp>,
        pub description: ApiShieldSchemasDescription,
        pub enabled: ApiShieldEnabled,
        pub expression: ApiShieldExpression,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<ApiShieldSchemasUuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub last_updated: ::std::option::Option<ApiShieldSchemasTimestamp>,
        pub selector: ApiShieldSelector,
        pub title: ApiShieldSchemasTitle,
    }

    impl ApiShieldRule {
        pub fn builder() -> crate::api::builder::ApiShieldRule {
            Default::default()
        }
    }

    ///`ApiShieldRuleProperties`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/api-shield_action"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-description"
    ///    },
    ///    "enabled": {
    ///      "$ref": "#/components/schemas/api-shield_enabled"
    ///    },
    ///    "expression": {
    ///      "$ref": "#/components/schemas/api-shield_expression"
    ///    },
    ///    "selector": {
    ///      "$ref": "#/components/schemas/api-shield_selector"
    ///    },
    ///    "title": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-title"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldRuleProperties {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub action: ::std::option::Option<ApiShieldAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<ApiShieldSchemasDescription>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub enabled: ::std::option::Option<ApiShieldEnabled>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expression: ::std::option::Option<ApiShieldExpression>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub selector: ::std::option::Option<ApiShieldSelector>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub title: ::std::option::Option<ApiShieldSchemasTitle>,
    }

    impl ::std::default::Default for ApiShieldRuleProperties {
        fn default() -> Self {
            Self {
                action: Default::default(),
                description: Default::default(),
                enabled: Default::default(),
                expression: Default::default(),
                selector: Default::default(),
                title: Default::default(),
            }
        }
    }

    impl ApiShieldRuleProperties {
        pub fn builder() -> crate::api::builder::ApiShieldRuleProperties {
            Default::default()
        }
    }

    ///`ApiShieldSchemaHosts`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "hosts",
    ///    "name",
    ///    "schema_id"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///    },
    ///    "hosts": {
    ///      "description": "Hosts serving the schema, e.g zone.host.com",
    ///      "readOnly": true,
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      },
    ///      "x-auditable": true
    ///    },
    ///    "name": {
    ///      "description": "Name of the schema",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "petstore schema"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "schema_id": {
    ///      "type": "string",
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///        },
    ///        {
    ///          "description": "A unique identifier of this schema",
    ///          "readOnly": true,
    ///          "type": "string",
    ///          "format": "uuid"
    ///        }
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldSchemaHosts {
        pub created_at: ApiShieldSchemasTimestamp,
        ///Hosts serving the schema, e.g zone.host.com
        pub hosts: ::std::vec::Vec<::std::string::String>,
        ///Name of the schema
        pub name: ::std::string::String,
        pub schema_id: ::uuid::Uuid,
    }

    impl ApiShieldSchemaHosts {
        pub fn builder() -> crate::api::builder::ApiShieldSchemaHosts {
            Default::default()
        }
    }

    ///`ApiShieldSchemaIssueNotification`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "code",
    ///    "message"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "description": "A unique error code that describes the kind of
    /// issue with the schema",
    ///      "type": "integer",
    ///      "minimum": 1000.0
    ///    },
    ///    "message": {
    ///      "description": "A short text explaining the issue with the schema",
    ///      "type": "string"
    ///    },
    ///    "source": {
    ///      "type": [
    ///        "object",
    ///        "null"
    ///      ],
    ///      "properties": {
    ///        "locations": {
    ///          "description": "A list of JSON path expression(s) that describe the location(s) of the issue within the provided resource. See [https://goessner.net/articles/JsonPath/](https://goessner.net/articles/JsonPath/) for JSONPath specification.",
    ///          "type": "array",
    ///          "items": {
    ///            "examples": [
    ///              ".paths[\"/user/{username}\"].put"
    ///            ],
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
    pub struct ApiShieldSchemaIssueNotification {
        ///A unique error code that describes the kind of issue with the schema
        pub code: i64,
        ///A short text explaining the issue with the schema
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<ApiShieldSchemaIssueNotificationSource>,
    }

    impl ApiShieldSchemaIssueNotification {
        pub fn builder() -> crate::api::builder::ApiShieldSchemaIssueNotification {
            Default::default()
        }
    }

    ///`ApiShieldSchemaIssueNotificationSource`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "locations": {
    ///      "description": "A list of JSON path expression(s) that describe the location(s) of the issue within the provided resource. See [https://goessner.net/articles/JsonPath/](https://goessner.net/articles/JsonPath/) for JSONPath specification.",
    ///      "type": "array",
    ///      "items": {
    ///        "examples": [
    ///          ".paths[\"/user/{username}\"].put"
    ///        ],
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldSchemaIssueNotificationSource {
        ///A list of JSON path expression(s) that describe the location(s) of the issue within the provided resource. See [https://goessner.net/articles/JsonPath/](https://goessner.net/articles/JsonPath/) for JSONPath specification.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub locations: ::std::vec::Vec<::std::string::String>,
    }

    impl ::std::default::Default for ApiShieldSchemaIssueNotificationSource {
        fn default() -> Self {
            Self {
                locations: Default::default(),
            }
        }
    }

    impl ApiShieldSchemaIssueNotificationSource {
        pub fn builder() -> crate::api::builder::ApiShieldSchemaIssueNotificationSource {
            Default::default()
        }
    }

    ///`ApiShieldSchemaResponseDiscovery`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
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
    ///            "schemas",
    ///            "timestamp"
    ///          ],
    ///          "properties": {
    ///            "schemas": {
    ///              "type": "array",
    ///              "items": {
    ///                "$ref": "#/components/schemas/api-shield_openapi"
    ///              }
    ///            },
    ///            "timestamp": {
    ///              "$ref": "#/components/schemas/api-shield_schemas-timestamp"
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
    pub struct ApiShieldSchemaResponseDiscovery {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        pub result: ApiShieldSchemaResponseDiscoveryResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldSchemaResponseDiscovery {
        pub fn builder() -> crate::api::builder::ApiShieldSchemaResponseDiscovery {
            Default::default()
        }
    }

    ///`ApiShieldSchemaResponseDiscoveryResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "schemas",
    ///    "timestamp"
    ///  ],
    ///  "properties": {
    ///    "schemas": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/api-shield_openapi"
    ///      }
    ///    },
    ///    "timestamp": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldSchemaResponseDiscoveryResult {
        pub schemas: ::std::vec::Vec<ApiShieldOpenapi>,
        pub timestamp: ApiShieldSchemasTimestamp,
    }

    impl ApiShieldSchemaResponseDiscoveryResult {
        pub fn builder() -> crate::api::builder::ApiShieldSchemaResponseDiscoveryResult {
            Default::default()
        }
    }

    ///`ApiShieldSchemaResponseWithThresholds`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "properties": {
    ///            "schemas": {
    ///              "type": "array",
    ///              "items": {
    ///                "$ref":
    /// "#/components/schemas/api-shield_openapi-with-thresholds"
    ///              }
    ///            },
    ///            "timestamp": {
    ///              "type": "string",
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
    pub struct ApiShieldSchemaResponseWithThresholds {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        pub result: ApiShieldSchemaResponseWithThresholdsResult,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldSchemaResponseWithThresholds {
        pub fn builder() -> crate::api::builder::ApiShieldSchemaResponseWithThresholds {
            Default::default()
        }
    }

    ///`ApiShieldSchemaResponseWithThresholdsResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "schemas": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/api-shield_openapi-with-thresholds"
    ///      }
    ///    },
    ///    "timestamp": {
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldSchemaResponseWithThresholdsResult {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub schemas: ::std::vec::Vec<ApiShieldOpenapiWithThresholds>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub timestamp: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for ApiShieldSchemaResponseWithThresholdsResult {
        fn default() -> Self {
            Self {
                schemas: Default::default(),
                timestamp: Default::default(),
            }
        }
    }

    impl ApiShieldSchemaResponseWithThresholdsResult {
        pub fn builder() -> crate::api::builder::ApiShieldSchemaResponseWithThresholdsResult {
            Default::default()
        }
    }

    ///`ApiShieldSchemaValidationEnableValidationForASchemaBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "validation_enabled": {
    ///      "allOf": [
    ///        {
    ///          "$ref":
    /// "#/components/schemas/api-shield_old_validation_enabled"
    ///        },
    ///        {
    ///          "enum": [
    ///            true
    ///          ]
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldSchemaValidationEnableValidationForASchemaBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_enabled: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for ApiShieldSchemaValidationEnableValidationForASchemaBody {
        fn default() -> Self {
            Self {
                validation_enabled: Default::default(),
            }
        }
    }

    impl ApiShieldSchemaValidationEnableValidationForASchemaBody {
        pub fn builder() -> crate::api::builder::ApiShieldSchemaValidationEnableValidationForASchemaBody {
            Default::default()
        }
    }

    ///`ApiShieldSchemaValidationPostSchemaBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "file",
    ///    "kind"
    ///  ],
    ///  "properties": {
    ///    "file": {
    ///      "description": "Schema file bytes",
    ///      "type": "string",
    ///      "format": "binary"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/api-shield_old_kind"
    ///    },
    ///    "name": {
    ///      "description": "Name of the schema",
    ///      "examples": [
    ///        "petstore schema"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "validation_enabled": {
    ///      "description": "Flag whether schema is enabled for validation.",
    ///      "type": "string",
    ///      "enum": [
    ///        "true",
    ///        "false"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldSchemaValidationPostSchemaBody {
        ///Schema file bytes
        pub file: ::std::string::String,
        pub kind: ApiShieldOldKind,
        ///Name of the schema
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        ///Flag whether schema is enabled for validation.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub validation_enabled:
            ::std::option::Option<ApiShieldSchemaValidationPostSchemaBodyValidationEnabled>,
    }

    impl ApiShieldSchemaValidationPostSchemaBody {
        pub fn builder() -> crate::api::builder::ApiShieldSchemaValidationPostSchemaBody {
            Default::default()
        }
    }

    ///A human-readable description that gives more details than `title`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A human-readable description that gives more details
    /// than `title`.",
    ///  "examples": [
    ///    "Long description for Token Validation Rule"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 500,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ApiShieldSchemasDescription(::std::string::String);

    impl ::std::ops::Deref for ApiShieldSchemasDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldSchemasDescription> for ::std::string::String {
        fn from(value: ApiShieldSchemasDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ApiShieldSchemasDescription {
        type Err = crate::api::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            if value.chars().count() > 500usize {
                return Err("longer than 500 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldSchemasDescription {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ApiShieldSchemasDescription {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ApiShieldSchemasDescription {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ApiShieldSchemasDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::api::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ApiShieldSchemasIdentifier`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_identifier"
    ///    },
    ///    {
    ///      "readOnly": true,
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldSchemasIdentifier(pub ApiShieldIdentifier);

    impl ::std::ops::Deref for ApiShieldSchemasIdentifier {
        type Target = ApiShieldIdentifier;
        fn deref(&self) -> &ApiShieldIdentifier {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldSchemasIdentifier> for ApiShieldIdentifier {
        fn from(value: ApiShieldSchemasIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<ApiShieldIdentifier> for ApiShieldSchemasIdentifier {
        fn from(value: ApiShieldIdentifier) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldSchemasIdentifier {
        type Err = <ApiShieldIdentifier as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldSchemasIdentifier {
        type Error = <ApiShieldIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldSchemasIdentifier {
        type Error = <ApiShieldIdentifier as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldSchemasIdentifier {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ApiShieldSchemasTimestamp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_timestamp"
    ///    },
    ///    {
    ///      "readOnly": true,
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldSchemasTimestamp(pub ApiShieldTimestamp);

    impl ::std::ops::Deref for ApiShieldSchemasTimestamp {
        type Target = ApiShieldTimestamp;
        fn deref(&self) -> &ApiShieldTimestamp {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldSchemasTimestamp> for ApiShieldTimestamp {
        fn from(value: ApiShieldSchemasTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<ApiShieldTimestamp> for ApiShieldSchemasTimestamp {
        fn from(value: ApiShieldTimestamp) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldSchemasTimestamp {
        type Err = <ApiShieldTimestamp as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldSchemasTimestamp {
        type Error = <ApiShieldTimestamp as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldSchemasTimestamp {
        type Error = <ApiShieldTimestamp as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldSchemasTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///A human-readable name for the rule.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A human-readable name for the rule.",
    ///  "examples": [
    ///    "Example Token Validation Rule"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 50,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ApiShieldSchemasTitle(::std::string::String);

    impl ::std::ops::Deref for ApiShieldSchemasTitle {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldSchemasTitle> for ::std::string::String {
        fn from(value: ApiShieldSchemasTitle) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ApiShieldSchemasTitle {
        type Err = crate::api::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            if value.chars().count() > 50usize {
                return Err("longer than 50 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldSchemasTitle {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ApiShieldSchemasTitle {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ApiShieldSchemasTitle {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ApiShieldSchemasTitle {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::api::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ApiShieldSchemasUuid`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "$ref": "#/components/schemas/api-shield_uuid"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldSchemasUuid(pub ApiShieldUuid);

    impl ::std::ops::Deref for ApiShieldSchemasUuid {
        type Target = ApiShieldUuid;
        fn deref(&self) -> &ApiShieldUuid {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldSchemasUuid> for ApiShieldUuid {
        fn from(value: ApiShieldSchemasUuid) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<ApiShieldUuid> for ApiShieldSchemasUuid {
        fn from(value: ApiShieldUuid) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldSchemasUuid {
        type Err = <ApiShieldUuid as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldSchemasUuid {
        type Error = <ApiShieldUuid as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldSchemasUuid {
        type Error = <ApiShieldUuid as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldSchemasUuid {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Select operations covered by this rule.
    ///
    ///For details on selectors, see the [Cloudflare Docs](https://developers.cloudflare.com/api-shield/security/jwt-validation/).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Select operations covered by this rule.\n\nFor details on selectors, see the [Cloudflare Docs](https://developers.cloudflare.com/api-shield/security/jwt-validation/).\n",
    ///  "type": "object",
    ///  "properties": {
    ///    "exclude": {
    ///      "description": "Ignore operations that were otherwise included by
    /// `include`.",
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "$ref": "#/components/schemas/api-shield_selector-exclude"
    ///      }
    ///    },
    ///    "include": {
    ///      "description": "Select all matching operations.",
    ///      "type": [
    ///        "array",
    ///        "null"
    ///      ],
    ///      "items": {
    ///        "$ref": "#/components/schemas/api-shield_selector-include"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldSelector {
        ///Ignore operations that were otherwise included by `include`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub exclude: ::std::option::Option<::std::vec::Vec<ApiShieldSelectorExclude>>,
        ///Select all matching operations.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub include: ::std::option::Option<::std::vec::Vec<ApiShieldSelectorInclude>>,
    }

    impl ::std::default::Default for ApiShieldSelector {
        fn default() -> Self {
            Self {
                exclude: Default::default(),
                include: Default::default(),
            }
        }
    }

    impl ApiShieldSelector {
        pub fn builder() -> crate::api::builder::ApiShieldSelector {
            Default::default()
        }
    }

    ///`ApiShieldSelectorExclude`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "operation_ids": {
    ///      "description": "Excluded operation IDs.",
    ///      "examples": [
    ///        [
    ///          "f9c5615e-fe15-48ce-bec6-cfc1946f1bec",
    ///          "56828eae-035a-4396-ba07-51c66d680a04"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldSelectorExclude {
        ///Excluded operation IDs.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub operation_ids: ::std::vec::Vec<ApiShieldSchemasUuid>,
    }

    impl ::std::default::Default for ApiShieldSelectorExclude {
        fn default() -> Self {
            Self {
                operation_ids: Default::default(),
            }
        }
    }

    impl ApiShieldSelectorExclude {
        pub fn builder() -> crate::api::builder::ApiShieldSelectorExclude {
            Default::default()
        }
    }

    ///`ApiShieldSelectorInclude`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "host": {
    ///      "description": "Included hostnames.",
    ///      "examples": [
    ///        [
    ///          "v1.example.com",
    ///          "v2.example.com"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/api-shield_host"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldSelectorInclude {
        ///Included hostnames.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub host: ::std::vec::Vec<ApiShieldHost>,
    }

    impl ::std::default::Default for ApiShieldSelectorInclude {
        fn default() -> Self {
            Self {
                host: Default::default(),
            }
        }
    }

    impl ApiShieldSelectorInclude {
        pub fn builder() -> crate::api::builder::ApiShieldSelectorInclude {
            Default::default()
        }
    }

    ///`ApiShieldSingleOperationResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_api-response-common"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "result"
    ///      ],
    ///      "properties": {
    ///        "result": {
    ///          "allOf": [
    ///            {
    ///              "$ref": "#/components/schemas/api-shield_operation"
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
    pub struct ApiShieldSingleOperationResponse {
        pub errors: ApiShieldMessages,
        pub messages: ApiShieldMessages,
        pub result: ApiShieldOperation,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl ApiShieldSingleOperationResponse {
        pub fn builder() -> crate::api::builder::ApiShieldSingleOperationResponse {
            Default::default()
        }
    }

    ///`ApiShieldStandardOperation`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_basic_operation"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "required": [
    ///        "last_updated",
    ///        "operation_id"
    ///      ],
    ///      "properties": {
    ///        "last_updated": {
    ///          "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///        },
    ///        "operation_id": {
    ///          "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldStandardOperation {
        pub endpoint: ApiShieldEndpoint,
        pub host: ApiShieldHost,
        pub last_updated: ApiShieldSchemasTimestamp,
        pub method: ApiShieldMethod,
        pub operation_id: ApiShieldSchemasUuid,
    }

    impl ApiShieldStandardOperation {
        pub fn builder() -> crate::api::builder::ApiShieldStandardOperation {
            Default::default()
        }
    }

    ///The suggested threshold in requests done by the same auth_id or
    /// period_seconds.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The suggested threshold in requests done by the same
    /// auth_id or period_seconds.",
    ///  "readOnly": true,
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldSuggestedThreshold(pub i64);

    impl ::std::ops::Deref for ApiShieldSuggestedThreshold {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldSuggestedThreshold> for i64 {
        fn from(value: ApiShieldSuggestedThreshold) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ApiShieldSuggestedThreshold {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldSuggestedThreshold {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldSuggestedThreshold {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldSuggestedThreshold {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldSuggestedThreshold {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ApiShieldTimestamp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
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
    pub struct ApiShieldTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for ApiShieldTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldTimestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: ApiShieldTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for ApiShieldTimestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ApiShieldTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ApiShieldTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ApiShieldTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ApiShieldTitle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "Example Token Validation Configuration"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 50,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ApiShieldTitle(::std::string::String);

    impl ::std::ops::Deref for ApiShieldTitle {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldTitle> for ::std::string::String {
        fn from(value: ApiShieldTitle) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ApiShieldTitle {
        type Err = crate::api::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            if value.chars().count() > 50usize {
                return Err("longer than 50 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldTitle {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ApiShieldTitle {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ApiShieldTitle {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ApiShieldTitle {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::api::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ApiShieldTokenConfiguration`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "credentials",
    ///    "description",
    ///    "id",
    ///    "last_updated",
    ///    "title",
    ///    "token_sources",
    ///    "token_type"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///    },
    ///    "credentials": {
    ///      "$ref": "#/components/schemas/api-shield_credentials"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/api-shield_description"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-uuid"
    ///    },
    ///    "last_updated": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///    },
    ///    "title": {
    ///      "$ref": "#/components/schemas/api-shield_title"
    ///    },
    ///    "token_sources": {
    ///      "$ref": "#/components/schemas/api-shield_token_sources"
    ///    },
    ///    "token_type": {
    ///      "$ref": "#/components/schemas/api-shield_token_type"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldTokenConfiguration {
        pub created_at: ApiShieldSchemasTimestamp,
        pub credentials: ApiShieldCredentials,
        pub description: ApiShieldDescription,
        pub id: ApiShieldSchemasUuid,
        pub last_updated: ApiShieldSchemasTimestamp,
        pub title: ApiShieldTitle,
        pub token_sources: ApiShieldTokenSources,
        pub token_type: ApiShieldTokenType,
    }

    impl ApiShieldTokenConfiguration {
        pub fn builder() -> crate::api::builder::ApiShieldTokenConfiguration {
            Default::default()
        }
    }

    ///`ApiShieldTokenSources`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    [
    ///      "http.request.headers[\"x-auth\"][0]",
    ///      "http.request.cookies[\"Authorization\"][0]"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "anyOf": [
    ///      {
    ///        "$ref": "#/components/schemas/api-shield_header"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/api-shield_cookie"
    ///      }
    ///    ]
    ///  },
    ///  "maxItems": 4,
    ///  "minItems": 1
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ApiShieldTokenSources(pub ::std::vec::Vec<ApiShieldTokenSourcesItem>);

    impl ::std::ops::Deref for ApiShieldTokenSources {
        type Target = ::std::vec::Vec<ApiShieldTokenSourcesItem>;
        fn deref(&self) -> &::std::vec::Vec<ApiShieldTokenSourcesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldTokenSources> for ::std::vec::Vec<ApiShieldTokenSourcesItem> {
        fn from(value: ApiShieldTokenSources) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ApiShieldTokenSourcesItem>> for ApiShieldTokenSources {
        fn from(value: ::std::vec::Vec<ApiShieldTokenSourcesItem>) -> Self {
            Self(value)
        }
    }

    ///`ApiShieldTokenSourcesItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_header"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/api-shield_cookie"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldTokenSourcesItem {
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_0: ::std::option::Option<ApiShieldHeader>,
        #[serde(
            flatten,
            default,
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        pub subtype_1: ::std::option::Option<ApiShieldCookie>,
    }

    impl ::std::default::Default for ApiShieldTokenSourcesItem {
        fn default() -> Self {
            Self {
                subtype_0: Default::default(),
                subtype_1: Default::default(),
            }
        }
    }

    impl ApiShieldTokenSourcesItem {
        pub fn builder() -> crate::api::builder::ApiShieldTokenSourcesItem {
            Default::default()
        }
    }

    ///`ApiShieldTrafficStats`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "readOnly": true,
    ///  "type": "object",
    ///  "properties": {
    ///    "traffic_stats": {
    ///      "type": "object",
    ///      "required": [
    ///        "last_updated",
    ///        "period_seconds",
    ///        "requests"
    ///      ],
    ///      "properties": {
    ///        "last_updated": {
    ///          "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///        },
    ///        "period_seconds": {
    ///          "description": "The period in seconds these statistics were
    /// computed over",
    ///          "readOnly": true,
    ///          "examples": [
    ///            3600
    ///          ],
    ///          "type": "integer",
    ///          "x-auditable": true
    ///        },
    ///        "requests": {
    ///          "description": "The average number of requests seen during this
    /// period",
    ///          "readOnly": true,
    ///          "examples": [
    ///            1987.06
    ///          ],
    ///          "type": "number",
    ///          "format": "float",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldTrafficStats {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub traffic_stats: ::std::option::Option<ApiShieldTrafficStatsTrafficStats>,
    }

    impl ::std::default::Default for ApiShieldTrafficStats {
        fn default() -> Self {
            Self {
                traffic_stats: Default::default(),
            }
        }
    }

    impl ApiShieldTrafficStats {
        pub fn builder() -> crate::api::builder::ApiShieldTrafficStats {
            Default::default()
        }
    }

    ///`ApiShieldTrafficStatsTrafficStats`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "last_updated",
    ///    "period_seconds",
    ///    "requests"
    ///  ],
    ///  "properties": {
    ///    "last_updated": {
    ///      "$ref": "#/components/schemas/api-shield_schemas-timestamp"
    ///    },
    ///    "period_seconds": {
    ///      "description": "The period in seconds these statistics were
    /// computed over",
    ///      "readOnly": true,
    ///      "examples": [
    ///        3600
    ///      ],
    ///      "type": "integer",
    ///      "x-auditable": true
    ///    },
    ///    "requests": {
    ///      "description": "The average number of requests seen during this
    /// period",
    ///      "readOnly": true,
    ///      "examples": [
    ///        1987.06
    ///      ],
    ///      "type": "number",
    ///      "format": "float",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ApiShieldTrafficStatsTrafficStats {
        pub last_updated: ApiShieldSchemasTimestamp,
        ///The period in seconds these statistics were computed over
        pub period_seconds: i64,
        pub requests: f32,
    }

    impl ApiShieldTrafficStatsTrafficStats {
        pub fn builder() -> crate::api::builder::ApiShieldTrafficStatsTrafficStats {
            Default::default()
        }
    }

    ///UUID.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "UUID.",
    ///  "examples": [
    ///    "f174e90a-fafe-4643-bbbc-4a0ed4fc8415"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 36,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ApiShieldUuid(::std::string::String);

    impl ::std::ops::Deref for ApiShieldUuid {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ApiShieldUuid> for ::std::string::String {
        fn from(value: ApiShieldUuid) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ApiShieldUuid {
        type Err = crate::api::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            if value.chars().count() > 36usize {
                return Err("longer than 36 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ApiShieldUuid {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ApiShieldUuid {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ApiShieldUuid {
        type Error = crate::api::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::api::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ApiShieldUuid {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::api::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
