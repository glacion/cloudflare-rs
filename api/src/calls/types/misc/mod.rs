use crate::calls::types::*;

    ///The account identifier tag.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The account identifier tag.",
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
    pub struct CallsAccountIdentifier(::std::string::String);

    impl ::std::ops::Deref for CallsAccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CallsAccountIdentifier> for ::std::string::String {
        fn from(value: CallsAccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CallsAccountIdentifier {
        type Err = crate::calls::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CallsAccountIdentifier {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CallsAccountIdentifier {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CallsAccountIdentifier {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CallsAccountIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::calls::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CallsApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/calls_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/calls_messages"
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
    pub struct CallsApiResponseCommon {
        pub errors: CallsMessages,
        pub messages: CallsMessages,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CallsApiResponseCommon {
        pub fn builder() -> crate::calls::builder::CallsApiResponseCommon {
            Default::default()
        }
    }

    ///`CallsApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/calls_messages"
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
    ///          "$ref": "#/components/schemas/calls_messages"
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
    pub struct CallsApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<CallsApiResponseCommonFailureErrorsItem>,
        pub messages: CallsMessages,
        pub result: (),
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CallsApiResponseCommonFailure {
        pub fn builder() -> crate::calls::builder::CallsApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`CallsApiResponseCommonFailureErrorsItem`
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
    pub struct CallsApiResponseCommonFailureErrorsItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<CallsApiResponseCommonFailureErrorsItemSource>,
    }

    impl CallsApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::calls::builder::CallsApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`CallsApiResponseCommonFailureErrorsItemSource`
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
    pub struct CallsApiResponseCommonFailureErrorsItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CallsApiResponseCommonFailureErrorsItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl CallsApiResponseCommonFailureErrorsItemSource {
        pub fn builder() -> crate::calls::builder::CallsApiResponseCommonFailureErrorsItemSource {
            Default::default()
        }
    }

    ///`CallsApiResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/calls_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CallsApiResponseSingle(pub CallsApiResponseCommon);

    impl ::std::ops::Deref for CallsApiResponseSingle {
        type Target = CallsApiResponseCommon;
        fn deref(&self) -> &CallsApiResponseCommon {
            &self.0
        }
    }

    impl ::std::convert::From<CallsApiResponseSingle> for CallsApiResponseCommon {
        fn from(value: CallsApiResponseSingle) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<CallsApiResponseCommon> for CallsApiResponseSingle {
        fn from(value: CallsApiResponseCommon) -> Self {
            Self(value)
        }
    }

    ///`CallsApp`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "created": {
    ///      "$ref": "#/components/schemas/calls_created"
    ///    },
    ///    "modified": {
    ///      "$ref": "#/components/schemas/calls_modified"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/calls_name"
    ///    },
    ///    "uid": {
    ///      "$ref": "#/components/schemas/calls_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsApp {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created: ::std::option::Option<CallsCreated>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified: ::std::option::Option<CallsModified>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CallsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub uid: ::std::option::Option<CallsIdentifier>,
    }

    impl ::std::default::Default for CallsApp {
        fn default() -> Self {
            Self {
                created: Default::default(),
                modified: Default::default(),
                name: Default::default(),
                uid: Default::default(),
            }
        }
    }

    impl CallsApp {
        pub fn builder() -> crate::calls::builder::CallsApp {
            Default::default()
        }
    }

    ///`CallsAppEditableFields`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "name": {
    ///      "$ref": "#/components/schemas/calls_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsAppEditableFields {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CallsName>,
    }

    impl ::std::default::Default for CallsAppEditableFields {
        fn default() -> Self {
            Self {
                name: Default::default(),
            }
        }
    }

    impl CallsAppEditableFields {
        pub fn builder() -> crate::calls::builder::CallsAppEditableFields {
            Default::default()
        }
    }

    ///`CallsAppResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/calls_api-response-common"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/calls_app"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsAppResponseCollection {
        pub errors: CallsMessages,
        pub messages: CallsMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<CallsApp>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CallsAppResponseCollection {
        pub fn builder() -> crate::calls::builder::CallsAppResponseCollection {
            Default::default()
        }
    }

    ///`CallsAppResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/calls_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/calls_app"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsAppResponseSingle {
        pub errors: CallsMessages,
        pub messages: CallsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CallsApp>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CallsAppResponseSingle {
        pub fn builder() -> crate::calls::builder::CallsAppResponseSingle {
            Default::default()
        }
    }

    ///`CallsAppResponseSingleWithSecret`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/calls_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/calls_app_with_secret"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsAppResponseSingleWithSecret {
        pub errors: CallsMessages,
        pub messages: CallsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CallsAppWithSecret>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CallsAppResponseSingleWithSecret {
        pub fn builder() -> crate::calls::builder::CallsAppResponseSingleWithSecret {
            Default::default()
        }
    }

    ///`CallsAppWithSecret`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "created": {
    ///      "$ref": "#/components/schemas/calls_created"
    ///    },
    ///    "modified": {
    ///      "$ref": "#/components/schemas/calls_modified"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/calls_name"
    ///    },
    ///    "secret": {
    ///      "$ref": "#/components/schemas/calls_secret"
    ///    },
    ///    "uid": {
    ///      "$ref": "#/components/schemas/calls_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsAppWithSecret {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created: ::std::option::Option<CallsCreated>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified: ::std::option::Option<CallsModified>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CallsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub secret: ::std::option::Option<CallsSecret>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub uid: ::std::option::Option<CallsIdentifier>,
    }

    impl ::std::default::Default for CallsAppWithSecret {
        fn default() -> Self {
            Self {
                created: Default::default(),
                modified: Default::default(),
                name: Default::default(),
                secret: Default::default(),
                uid: Default::default(),
            }
        }
    }

    impl CallsAppWithSecret {
        pub fn builder() -> crate::calls::builder::CallsAppWithSecret {
            Default::default()
        }
    }

    ///The date and time the item was created.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The date and time the item was created.",
    ///  "examples": [
    ///    "2014-01-02T02:20:00Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CallsCreated(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for CallsCreated {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<CallsCreated> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: CallsCreated) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for CallsCreated {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CallsCreated {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CallsCreated {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CallsCreated {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CallsCreated {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///A Cloudflare-generated unique identifier for a item.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A Cloudflare-generated unique identifier for a item.",
    ///  "examples": [
    ///    "2a95132c15732412d22c1476fa83f27a"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 32,
    ///  "minLength": 32,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CallsIdentifier(::std::string::String);

    impl ::std::ops::Deref for CallsIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CallsIdentifier> for ::std::string::String {
        fn from(value: CallsIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CallsIdentifier {
        type Err = crate::calls::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CallsIdentifier {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CallsIdentifier {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CallsIdentifier {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CallsIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::calls::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CallsMessages`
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
    pub struct CallsMessages(pub ::std::vec::Vec<CallsMessagesItem>);

    impl ::std::ops::Deref for CallsMessages {
        type Target = ::std::vec::Vec<CallsMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<CallsMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<CallsMessages> for ::std::vec::Vec<CallsMessagesItem> {
        fn from(value: CallsMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<CallsMessagesItem>> for CallsMessages {
        fn from(value: ::std::vec::Vec<CallsMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`CallsMessagesItem`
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
    pub struct CallsMessagesItem {
        pub code: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub documentation_url: ::std::option::Option<::std::string::String>,
        pub message: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub source: ::std::option::Option<CallsMessagesItemSource>,
    }

    impl CallsMessagesItem {
        pub fn builder() -> crate::calls::builder::CallsMessagesItem {
            Default::default()
        }
    }

    ///`CallsMessagesItemSource`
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
    pub struct CallsMessagesItemSource {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pointer: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for CallsMessagesItemSource {
        fn default() -> Self {
            Self {
                pointer: Default::default(),
            }
        }
    }

    impl CallsMessagesItemSource {
        pub fn builder() -> crate::calls::builder::CallsMessagesItemSource {
            Default::default()
        }
    }

    ///The date and time the item was last modified.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The date and time the item was last modified.",
    ///  "examples": [
    ///    "2014-01-02T02:20:00Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time"
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct CallsModified(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for CallsModified {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<CallsModified> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: CallsModified) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for CallsModified {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for CallsModified {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for CallsModified {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for CallsModified {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for CallsModified {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Bearer token
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Bearer token",
    ///  "examples": [
    ///    "66bcf64aa8907b9f9d90ac17746a77ce394c393b92b3916633dc02846e608ad4"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 64,
    ///  "x-sensitive": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CallsSecret(::std::string::String);

    impl ::std::ops::Deref for CallsSecret {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CallsSecret> for ::std::string::String {
        fn from(value: CallsSecret) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CallsSecret {
        type Err = crate::calls::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 64usize {
                return Err("shorter than 64 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CallsSecret {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CallsSecret {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CallsSecret {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CallsSecret {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::calls::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///Bearer token
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Bearer token",
    ///  "examples": [
    ///    "66bcf64aa8907b9f9d90ac17746a77ce394c393b92b3916633dc02846e608ad4"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 64,
    ///  "minLength": 64,
    ///  "x-sensitive": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct CallsTurnKey(::std::string::String);

    impl ::std::ops::Deref for CallsTurnKey {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<CallsTurnKey> for ::std::string::String {
        fn from(value: CallsTurnKey) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for CallsTurnKey {
        type Err = crate::calls::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            if value.chars().count() > 64usize {
                return Err("longer than 64 characters".into());
            }
            if value.chars().count() < 64usize {
                return Err("shorter than 64 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for CallsTurnKey {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CallsTurnKey {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CallsTurnKey {
        type Error = crate::calls::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::calls::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for CallsTurnKey {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::calls::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`CallsTurnKeyCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/calls_api-response-common"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/calls_turn_key_object"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsTurnKeyCollection {
        pub errors: CallsMessages,
        pub messages: CallsMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<CallsTurnKeyObject>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CallsTurnKeyCollection {
        pub fn builder() -> crate::calls::builder::CallsTurnKeyCollection {
            Default::default()
        }
    }

    ///`CallsTurnKeyEditableFields`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "name": {
    ///      "$ref": "#/components/schemas/calls_turn_key_name"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsTurnKeyEditableFields {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CallsTurnKeyName>,
    }

    impl ::std::default::Default for CallsTurnKeyEditableFields {
        fn default() -> Self {
            Self {
                name: Default::default(),
            }
        }
    }

    impl CallsTurnKeyEditableFields {
        pub fn builder() -> crate::calls::builder::CallsTurnKeyEditableFields {
            Default::default()
        }
    }

    ///`CallsTurnKeyObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "created": {
    ///      "$ref": "#/components/schemas/calls_created"
    ///    },
    ///    "modified": {
    ///      "$ref": "#/components/schemas/calls_modified"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/calls_name"
    ///    },
    ///    "uid": {
    ///      "$ref": "#/components/schemas/calls_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsTurnKeyObject {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created: ::std::option::Option<CallsCreated>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified: ::std::option::Option<CallsModified>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CallsName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub uid: ::std::option::Option<CallsIdentifier>,
    }

    impl ::std::default::Default for CallsTurnKeyObject {
        fn default() -> Self {
            Self {
                created: Default::default(),
                modified: Default::default(),
                name: Default::default(),
                uid: Default::default(),
            }
        }
    }

    impl CallsTurnKeyObject {
        pub fn builder() -> crate::calls::builder::CallsTurnKeyObject {
            Default::default()
        }
    }

    ///`CallsTurnKeyResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/calls_api-response-common"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/calls_turn_key_object"
    ///          }
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsTurnKeyResponseCollection {
        pub errors: CallsMessages,
        pub messages: CallsMessages,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub result: ::std::vec::Vec<CallsTurnKeyObject>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CallsTurnKeyResponseCollection {
        pub fn builder() -> crate::calls::builder::CallsTurnKeyResponseCollection {
            Default::default()
        }
    }

    ///`CallsTurnKeyResponseSingle`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/calls_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/calls_turn_key_object"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsTurnKeyResponseSingle {
        pub errors: CallsMessages,
        pub messages: CallsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CallsTurnKeyObject>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CallsTurnKeyResponseSingle {
        pub fn builder() -> crate::calls::builder::CallsTurnKeyResponseSingle {
            Default::default()
        }
    }

    ///`CallsTurnKeySingleWithSecret`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/calls_api-response-single"
    ///    },
    ///    {
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/calls_turn_key_with_key"
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsTurnKeySingleWithSecret {
        pub errors: CallsMessages,
        pub messages: CallsMessages,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result: ::std::option::Option<CallsTurnKeyWithKey>,
        ///Whether the API call was successful.
        pub success: bool,
    }

    impl CallsTurnKeySingleWithSecret {
        pub fn builder() -> crate::calls::builder::CallsTurnKeySingleWithSecret {
            Default::default()
        }
    }

    ///`CallsTurnKeyWithKey`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "created": {
    ///      "$ref": "#/components/schemas/calls_created"
    ///    },
    ///    "key": {
    ///      "$ref": "#/components/schemas/calls_turn_key"
    ///    },
    ///    "modified": {
    ///      "$ref": "#/components/schemas/calls_modified"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/calls_turn_key_name"
    ///    },
    ///    "uid": {
    ///      "$ref": "#/components/schemas/calls_identifier"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CallsTurnKeyWithKey {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created: ::std::option::Option<CallsCreated>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub key: ::std::option::Option<CallsTurnKey>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub modified: ::std::option::Option<CallsModified>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<CallsTurnKeyName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub uid: ::std::option::Option<CallsIdentifier>,
    }

    impl ::std::default::Default for CallsTurnKeyWithKey {
        fn default() -> Self {
            Self {
                created: Default::default(),
                key: Default::default(),
                modified: Default::default(),
                name: Default::default(),
                uid: Default::default(),
            }
        }
    }

    impl CallsTurnKeyWithKey {
        pub fn builder() -> crate::calls::builder::CallsTurnKeyWithKey {
            Default::default()
        }
    }
