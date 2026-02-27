use crate::fraud::types::*;

    ///`FraudApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/fraud_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/fraud_messages"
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
    pub struct FraudApiResponseCommon {
        pub errors: FraudMessages,
        pub messages: FraudMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl FraudApiResponseCommon {
        pub fn builder() -> crate::fraud::builder::FraudApiResponseCommon {
            Default::default()
        }
    }

    ///`FraudApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/fraud_messages"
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
    ///          "$ref": "#/components/schemas/fraud_messages"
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
    pub struct FraudApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<FraudApiResponseCommonFailureErrorsItem>,
        pub messages: FraudMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl FraudApiResponseCommonFailure {
        pub fn builder() -> crate::fraud::builder::FraudApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`FraudApiResponseCommonFailureErrorsItem`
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
    pub struct FraudApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<FraudApiResponseCommonFailureErrorsItemSource>,
    }

    impl FraudApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::fraud::builder::FraudApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`FraudApiResponseCommonFailureErrorsItemSource`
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
    pub struct FraudApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FraudApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl FraudApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::fraud::builder::FraudApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`FraudApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/fraud_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FraudApiResponseSingle(pub FraudApiResponseCommon);

    impl ::std::ops::Deref for FraudApiResponseSingle {
        type Target = FraudApiResponseCommon;
        fn deref(&self) -> &FraudApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<FraudApiResponseSingle> for FraudApiResponseCommon {
        fn from(value: FraudApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<FraudApiResponseCommon> for FraudApiResponseSingle {
        fn from(value: FraudApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`FraudFraudSettingsResponseBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/fraud_api-response-single"
    ///    },
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/fraud_fraud_settings"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct FraudFraudSettingsResponseBody {
        pub errors: FraudMessages,
        pub messages: FraudMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<FraudFraudSettings>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl FraudFraudSettingsResponseBody {
        pub fn builder() -> crate::fraud::builder::FraudFraudSettingsResponseBody {
            Default::default()
        }
    }

    ///`FraudMessages`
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
    pub struct FraudMessages(pub ::std::vec::Vec<FraudMessagesItem>);

    impl ::std::ops::Deref for FraudMessages {
        type Target = ::std::vec::Vec<FraudMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<FraudMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<FraudMessages> for ::std::vec::Vec<FraudMessagesItem> {
        fn from(value: FraudMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<FraudMessagesItem>> for FraudMessages {
        fn from(value: ::std::vec::Vec<FraudMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`FraudMessagesItem`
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
    pub struct FraudMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<FraudMessagesItemSource>,
    }

    impl FraudMessagesItem {
        pub fn builder() -> crate::fraud::builder::FraudMessagesItem {
            Default::default()
        }
    }

    ///`FraudMessagesItemSource`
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
    pub struct FraudMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for FraudMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl FraudMessagesItemSource {
        pub fn builder() -> crate::fraud::builder::FraudMessagesItemSource {
            Default::default()
        }
    }

    ///List of expressions to detect usernames in write HTTP requests.
    ///
    /// - Maximum of 10 expressions.
    /// - Omit or set to null to leave unchanged on update.
    /// - Provide an empty array `[]` to clear all expressions on update.
    /// - Invalid expressions will result in a 10400 Bad Request with details in
    ///   the `messages` array.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "List of expressions to detect usernames in write HTTP
    /// requests.\n\n- Maximum of 10 expressions.\n- Omit or set to null to
    /// leave unchanged on update.\n- Provide an empty array `[]` to clear all
    /// expressions on update.\n- Invalid expressions will result in a 10400 Bad
    /// Request with details in the `messages` array.\n",
    ///  "examples": [
    ///    [
    ///      "http.request.body.form[\"username\"][0]",
    ///      "lookup_json_string(http.request.body.raw, \"username\")"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string",
    ///    "x-auditable": true
    ///  },
    ///  "maxItems": 10
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct FraudUsernameExpressions(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for FraudUsernameExpressions {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<FraudUsernameExpressions> for ::std::vec::Vec<::std::string::String> {
        fn from(value: FraudUsernameExpressions) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for FraudUsernameExpressions {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }
