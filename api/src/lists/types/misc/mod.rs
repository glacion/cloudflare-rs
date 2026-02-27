use crate::lists::types::*;

    ///The Account ID for this resource.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The Account ID for this resource.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "023e105f4ecef8ad9ca31a8372d0c353"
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
    pub struct ListsAccountId(::std::string::String);

    impl ::std::ops::Deref for ListsAccountId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ListsAccountId> for ::std::string::String {
        fn from(value: ListsAccountId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ListsAccountId {
        type Err = crate::lists::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ListsAccountId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ListsAccountId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ListsAccountId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ListsAccountId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::lists::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ListsApiResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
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
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsApiResponseCollection {
        pub errors: ListsMessages,
        pub messages: ListsMessages,
        pub result: ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl ListsApiResponseCollection {
        pub fn builder() -> crate::lists::builder::ListsApiResponseCollection {
            Default::default()
        }
    }

    ///`ListsApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/lists_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/lists_messages"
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
    pub struct ListsApiResponseCommon {
        pub errors: ListsMessages,
        pub messages: ListsMessages,
        pub result: ListsApiResponseCommonResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl ListsApiResponseCommon {
        pub fn builder() -> crate::lists::builder::ListsApiResponseCommon {
            Default::default()
        }
    }

    ///`ListsApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/lists_messages"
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
    ///          "$ref": "#/components/schemas/lists_messages"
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
    pub struct ListsApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<ListsApiResponseCommonFailureErrorsItem>,
        pub messages: ListsMessages,
        pub result: (),
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl ListsApiResponseCommonFailure {
        pub fn builder() -> crate::lists::builder::ListsApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`ListsApiResponseCommonFailureErrorsItem`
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
    pub struct ListsApiResponseCommonFailureErrorsItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl ListsApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::lists::builder::ListsApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///`ListsApiResponseCommonResult`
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
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ListsApiResponseCommonResult {
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
        Array(::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>),
    }

    ///`ListsBulkOperationCompleted`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "completed",
    ///    "id",
    ///    "status"
    ///  ],
    ///  "properties": {
    ///    "completed": {
    ///      "$ref": "#/components/schemas/lists_completed"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/lists_operation_id"
    ///    },
    ///    "status": {
    ///      "description": "The current status of the asynchronous operation.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "completed"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "completed"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsBulkOperationCompleted {
        pub completed: ListsCompleted,
        pub id: ListsOperationId,
        ///The current status of the asynchronous operation.
        pub status: ListsBulkOperationCompletedStatus,
    }

    impl ListsBulkOperationCompleted {
        pub fn builder() -> crate::lists::builder::ListsBulkOperationCompleted {
            Default::default()
        }
    }

    ///`ListsBulkOperationFailed`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "completed",
    ///    "error",
    ///    "id",
    ///    "status"
    ///  ],
    ///  "properties": {
    ///    "completed": {
    ///      "$ref": "#/components/schemas/lists_completed"
    ///    },
    ///    "error": {
    ///      "description": "A message describing the error when the status is
    /// `failed`.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "This list is at the maximum number of items"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/lists_operation_id"
    ///    },
    ///    "status": {
    ///      "description": "The current status of the asynchronous operation.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "failed"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "failed"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsBulkOperationFailed {
        pub completed: ListsCompleted,
        ///A message describing the error when the status is `failed`.
        pub error: ::std::string::String,
        pub id: ListsOperationId,
        ///The current status of the asynchronous operation.
        pub status: ListsBulkOperationFailedStatus,
    }

    impl ListsBulkOperationFailed {
        pub fn builder() -> crate::lists::builder::ListsBulkOperationFailed {
            Default::default()
        }
    }

    ///`ListsBulkOperationPendingOrRunning`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "status"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "$ref": "#/components/schemas/lists_operation_id"
    ///    },
    ///    "status": {
    ///      "description": "The current status of the asynchronous operation.",
    ///      "readOnly": true,
    ///      "examples": [
    ///        "pending"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pending",
    ///        "running"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsBulkOperationPendingOrRunning {
        pub id: ListsOperationId,
        ///The current status of the asynchronous operation.
        pub status: ListsBulkOperationPendingOrRunningStatus,
    }

    impl ListsBulkOperationPendingOrRunning {
        pub fn builder() -> crate::lists::builder::ListsBulkOperationPendingOrRunning {
            Default::default()
        }
    }

    ///`ListsBulkOperationResponseSingle`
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
    ///          "$ref": "#/components/schemas/lists_operation"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsBulkOperationResponseSingle {
        pub errors: ListsMessages,
        pub messages: ListsMessages,
        pub result: ListsOperation,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl ListsBulkOperationResponseSingle {
        pub fn builder() -> crate::lists::builder::ListsBulkOperationResponseSingle {
            Default::default()
        }
    }

    ///`ListsDeleteListItemsBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "items": {
    ///      "type": "array",
    ///      "items": {
    ///        "examples": [
    ///          {
    ///            "id": "34b12448945f11eaa1b71c4d701ab86e"
    ///          }
    ///        ],
    ///        "type": "object",
    ///        "required": [
    ///          "id"
    ///        ],
    ///        "properties": {
    ///          "id": {
    ///            "description": "Defines the unique ID of the item in the
    /// List.",
    ///            "examples": [
    ///              "34b12448945f11eaa1b71c4d701ab86e"
    ///            ],
    ///            "type": "string",
    ///            "maxLength": 32,
    ///            "minLength": 32,
    ///            "x-auditable": true
    ///          }
    ///        }
    ///      },
    ///      "minItems": 1
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsDeleteListItemsBody {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub items: ::std::vec::Vec<ListsDeleteListItemsBodyItemsItem>,
    }

    impl ::std::default::Default for ListsDeleteListItemsBody {
        fn default() -> Self {
            Self {
                items: Default::default(),
            }
        }
    }

    impl ListsDeleteListItemsBody {
        pub fn builder() -> crate::lists::builder::ListsDeleteListItemsBody {
            Default::default()
        }
    }

    ///`ListsDeleteListItemsBodyItemsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "id": "34b12448945f11eaa1b71c4d701ab86e"
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "description": "Defines the unique ID of the item in the List.",
    ///      "examples": [
    ///        "34b12448945f11eaa1b71c4d701ab86e"
    ///      ],
    ///      "type": "string",
    ///      "maxLength": 32,
    ///      "minLength": 32,
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsDeleteListItemsBodyItemsItem {
        ///Defines the unique ID of the item in the List.
        pub id: ListsDeleteListItemsBodyItemsItemId,
    }

    impl ListsDeleteListItemsBodyItemsItem {
        pub fn builder() -> crate::lists::builder::ListsDeleteListItemsBodyItemsItem {
            Default::default()
        }
    }

    ///Defines the unique ID of the item in the List.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the unique ID of the item in the List.",
    ///  "examples": [
    ///    "34b12448945f11eaa1b71c4d701ab86e"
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
    pub struct ListsDeleteListItemsBodyItemsItemId(::std::string::String);

    impl ::std::ops::Deref for ListsDeleteListItemsBodyItemsItemId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ListsDeleteListItemsBodyItemsItemId> for ::std::string::String {
        fn from(value: ListsDeleteListItemsBodyItemsItemId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ListsDeleteListItemsBodyItemsItemId {
        type Err = crate::lists::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ListsDeleteListItemsBodyItemsItemId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ListsDeleteListItemsBodyItemsItemId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ListsDeleteListItemsBodyItemsItemId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ListsDeleteListItemsBodyItemsItemId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::lists::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///An informative summary of the list.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An informative summary of the list.",
    ///  "examples": [
    ///    "This is a note"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 500,
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ListsDescription(::std::string::String);

    impl ::std::ops::Deref for ListsDescription {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ListsDescription> for ::std::string::String {
        fn from(value: ListsDescription) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ListsDescription {
        type Err = crate::lists::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            if value.chars().count() > 500usize {
                return Err("longer than 500 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ListsDescription {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ListsDescription {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ListsDescription {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ListsDescription {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::lists::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ListsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_hostname_full"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_redirect_full"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ListsItem {
        IpFull(ListsListItemIpFull),
        HostnameFull(ListsListItemHostnameFull),
        RedirectFull(ListsListItemRedirectFull),
        AsnFull(ListsListItemAsnFull),
    }

    impl ::std::convert::From<ListsListItemIpFull> for ListsItem {
        fn from(value: ListsListItemIpFull) -> Self {
            Self::IpFull(value)
        }
    }

    impl ::std::convert::From<ListsListItemHostnameFull> for ListsItem {
        fn from(value: ListsListItemHostnameFull) -> Self {
            Self::HostnameFull(value)
        }
    }

    impl ::std::convert::From<ListsListItemRedirectFull> for ListsItem {
        fn from(value: ListsListItemRedirectFull) -> Self {
            Self::RedirectFull(value)
        }
    }

    impl ::std::convert::From<ListsListItemAsnFull> for ListsItem {
        fn from(value: ListsListItemAsnFull) -> Self {
            Self::AsnFull(value)
        }
    }

    ///Defines a non-negative 32 bit integer.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines a non-negative 32 bit integer.",
    ///  "examples": [
    ///    5567
    ///  ],
    ///  "type": "integer",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ListsItemAsn(pub i64);

    impl ::std::ops::Deref for ListsItemAsn {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ListsItemAsn> for i64 {
        fn from(value: ListsItemAsn) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<i64> for ListsItemAsn {
        fn from(value: i64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ListsItemAsn {
        type Err = <i64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ListsItemAsn {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ListsItemAsn {
        type Error = <i64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ListsItemAsn {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ListsItemBase`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    {
    ///      "comment": "Private IP address",
    ///      "created_on": "2020-01-01T08:00:00Z",
    ///      "id": "2c0fc9fa937b11eaa1b71c4d701ab86e",
    ///      "modified_on": "2020-01-10T14:00:00Z"
    ///    }
    ///  ],
    ///  "type": "object",
    ///  "required": [
    ///    "created_on",
    ///    "id",
    ///    "modified_on"
    ///  ],
    ///  "properties": {
    ///    "comment": {
    ///      "$ref": "#/components/schemas/lists_item_comment"
    ///    },
    ///    "created_on": {
    ///      "$ref": "#/components/schemas/lists_created_on"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/lists_item_id"
    ///    },
    ///    "modified_on": {
    ///      "$ref": "#/components/schemas/lists_modified_on"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsItemBase {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<ListsItemComment>,
        pub created_on: ListsCreatedOn,
        pub id: ListsItemId,
        pub modified_on: ListsModifiedOn,
    }

    impl ListsItemBase {
        pub fn builder() -> crate::lists::builder::ListsItemBase {
            Default::default()
        }
    }

    ///`ListsItemCommentObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "comment": {
    ///      "$ref": "#/components/schemas/lists_item_comment"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsItemCommentObject {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<ListsItemComment>,
    }

    impl ::std::default::Default for ListsItemCommentObject {
        fn default() -> Self {
            Self {
                comment: Default::default(),
            }
        }
    }

    impl ListsItemCommentObject {
        pub fn builder() -> crate::lists::builder::ListsItemCommentObject {
            Default::default()
        }
    }

    ///Valid characters for hostnames are ASCII(7) letters from a to z, the
    /// digits from 0 to 9, wildcards (*), and the hyphen (-).
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Valid characters for hostnames are ASCII(7) letters
    /// from a to z, the digits from 0 to 9, wildcards (*), and the hyphen
    /// (-).",
    ///  "required": [
    ///    "url_hostname"
    ///  ],
    ///  "properties": {
    ///    "exclude_exact_hostname": {
    ///      "description": "Only applies to wildcard hostnames (e.g.,
    /// *.example.com). When true (default), only subdomains are blocked. When
    /// false, both the root domain and subdomains are blocked.",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "url_hostname": {
    ///      "examples": [
    ///        "example.com"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsItemHostname {
        ///Only applies to wildcard hostnames (e.g., *.example.com). When true
        /// (default), only subdomains are blocked. When false, both the root
        /// domain and subdomains are blocked.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub exclude_exact_hostname: ::std::option::Option<bool>,
        pub url_hostname: ::std::string::String,
    }

    impl ListsItemHostname {
        pub fn builder() -> crate::lists::builder::ListsItemHostname {
            Default::default()
        }
    }

    ///Defines the unique ID of the item in the List.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Defines the unique ID of the item in the List.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "34b12448945f11eaa1b71c4d701ab86e"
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
    pub struct ListsItemId(::std::string::String);

    impl ::std::ops::Deref for ListsItemId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ListsItemId> for ::std::string::String {
        fn from(value: ListsItemId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ListsItemId {
        type Err = crate::lists::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ListsItemId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ListsItemId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ListsItemId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ListsItemId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::lists::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///The definition of the redirect.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The definition of the redirect.",
    ///  "required": [
    ///    "source_url",
    ///    "target_url"
    ///  ],
    ///  "properties": {
    ///    "include_subdomains": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "preserve_path_suffix": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "preserve_query_string": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "source_url": {
    ///      "examples": [
    ///        "example.com/arch"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "status_code": {
    ///      "type": "integer",
    ///      "enum": [
    ///        301,
    ///        302,
    ///        307,
    ///        308
    ///      ],
    ///      "x-auditable": true
    ///    },
    ///    "subpath_matching": {
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "target_url": {
    ///      "examples": [
    ///        "https://archlinux.org/"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsItemRedirect {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub include_subdomains: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub preserve_path_suffix: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub preserve_query_string: ::std::option::Option<bool>,
        pub source_url: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status_code: ::std::option::Option<ListsItemRedirectStatusCode>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub subpath_matching: ::std::option::Option<bool>,
        pub target_url: ::std::string::String,
    }

    impl ListsItemRedirect {
        pub fn builder() -> crate::lists::builder::ListsItemRedirect {
            Default::default()
        }
    }

    ///`ListsItemRedirectStatusCode`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "integer",
    ///  "enum": [
    ///    301,
    ///    302,
    ///    307,
    ///    308
    ///  ],
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ListsItemRedirectStatusCode(i64);

    impl ::std::ops::Deref for ListsItemRedirectStatusCode {
        type Target = i64;
        fn deref(&self) -> &i64 {
            &self.0
        }
    }

    impl ::std::convert::From<ListsItemRedirectStatusCode> for i64 {
        fn from(value: ListsItemRedirectStatusCode) -> Self {
            value.0
        }
    }

    impl ::std::convert::TryFrom<i64> for ListsItemRedirectStatusCode {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(value: i64) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            if ![301_i64, 302_i64, 307_i64, 308_i64].contains(&value) {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ListsItemRedirectStatusCode {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i64>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

    ///`ListsItemResponseSingle`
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
    ///          "$ref": "#/components/schemas/lists_item"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsItemResponseSingle {
        pub errors: ListsMessages,
        pub messages: ListsMessages,
        pub result: ListsItemResponseSingleResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl ListsItemResponseSingle {
        pub fn builder() -> crate::lists::builder::ListsItemResponseSingle {
            Default::default()
        }
    }

    ///`ListsItemResponseSingleResult`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "oneOf": [
    ///        {
    ///          "allOf": [
    ///            {},
    ///            {
    ///              "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///              }
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "allOf": [
    ///            {},
    ///            {
    ///              "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///              }
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "allOf": [
    ///            {},
    ///            {
    ///              "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///              }
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "allOf": [
    ///            {},
    ///            {
    ///              "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///              }
    ///            }
    ///          ]
    ///        }
    ///      ]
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
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ListsItemResponseSingleResult {
        Variant0 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<ListsItemComment>,
            created_on: ListsCreatedOn,
            id: ListsItemId,
            ip: ListsItemIp,
            modified_on: ListsModifiedOn,
        },
        Variant1 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<ListsItemComment>,
            created_on: ListsCreatedOn,
            hostname: ListsItemHostname,
            id: ListsItemId,
            modified_on: ListsModifiedOn,
        },
        Variant2 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<ListsItemComment>,
            created_on: ListsCreatedOn,
            id: ListsItemId,
            modified_on: ListsModifiedOn,
            redirect: ListsItemRedirect,
        },
        Variant3 {
            asn: ListsItemAsn,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<ListsItemComment>,
            created_on: ListsCreatedOn,
            id: ListsItemId,
            modified_on: ListsModifiedOn,
        },
    }

    ///`ListsItems`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "$ref": "#/components/schemas/lists_item"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ListsItems(pub ::std::vec::Vec<ListsItem>);

    impl ::std::ops::Deref for ListsItems {
        type Target = ::std::vec::Vec<ListsItem>;
        fn deref(&self) -> &::std::vec::Vec<ListsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ListsItems> for ::std::vec::Vec<ListsItem> {
        fn from(value: ListsItems) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ListsItem>> for ListsItems {
        fn from(value: ::std::vec::Vec<ListsItem>) -> Self {
            Self(value)
        }
    }

    ///`ListsItemsListResponseCollection`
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
    ///          "$ref": "#/components/schemas/lists_items"
    ///        },
    ///        "result_info": {
    ///          "type": "object",
    ///          "properties": {
    ///            "cursors": {
    ///              "type": "object",
    ///              "properties": {
    ///                "after": {
    ///                  "examples": [
    ///                    "yyy"
    ///                  ],
    ///                  "type": "string",
    ///                  "x-auditable": true
    ///                },
    ///                "before": {
    ///                  "examples": [
    ///                    "xxx"
    ///                  ],
    ///                  "type": "string",
    ///                  "x-auditable": true
    ///                }
    ///              }
    ///            }
    ///          }
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_api-response-collection"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsItemsListResponseCollection {
        pub errors: ListsMessages,
        pub messages: ListsMessages,
        pub result: ::std::vec::Vec<ListsItemsListResponseCollectionResultItem>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub result_info: ::std::option::Option<ListsItemsListResponseCollectionResultInfo>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl ListsItemsListResponseCollection {
        pub fn builder() -> crate::lists::builder::ListsItemsListResponseCollection {
            Default::default()
        }
    }

    ///`ListsItemsListResponseCollectionResultInfo`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "cursors": {
    ///      "type": "object",
    ///      "properties": {
    ///        "after": {
    ///          "examples": [
    ///            "yyy"
    ///          ],
    ///          "type": "string",
    ///          "x-auditable": true
    ///        },
    ///        "before": {
    ///          "examples": [
    ///            "xxx"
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
    pub struct ListsItemsListResponseCollectionResultInfo {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cursors: ::std::option::Option<ListsItemsListResponseCollectionResultInfoCursors>,
    }

    impl ::std::default::Default for ListsItemsListResponseCollectionResultInfo {
        fn default() -> Self {
            Self {
                cursors: Default::default(),
            }
        }
    }

    impl ListsItemsListResponseCollectionResultInfo {
        pub fn builder() -> crate::lists::builder::ListsItemsListResponseCollectionResultInfo {
            Default::default()
        }
    }

    ///`ListsItemsListResponseCollectionResultInfoCursors`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "after": {
    ///      "examples": [
    ///        "yyy"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "before": {
    ///      "examples": [
    ///        "xxx"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsItemsListResponseCollectionResultInfoCursors {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub after: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub before: ::std::option::Option<::std::string::String>,
    }

    impl ::std::default::Default for ListsItemsListResponseCollectionResultInfoCursors {
        fn default() -> Self {
            Self {
                after: Default::default(),
                before: Default::default(),
            }
        }
    }

    impl ListsItemsListResponseCollectionResultInfoCursors {
        pub fn builder() -> crate::lists::builder::ListsItemsListResponseCollectionResultInfoCursors {
            Default::default()
        }
    }

    ///`ListsItemsListResponseCollectionResultItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "allOf": [
    ///        {
    ///          "type": "object"
    ///        },
    ///        {
    ///          "allOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///              }
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "type": "object"
    ///        },
    ///        {
    ///          "allOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///              }
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "type": "object"
    ///        },
    ///        {
    ///          "allOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///              }
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        }
    ///      ]
    ///    },
    ///    {
    ///      "allOf": [
    ///        {
    ///          "type": "object"
    ///        },
    ///        {
    ///          "allOf": [
    ///            {
    ///              "type": "object"
    ///            },
    ///            {
    ///              "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///              }
    ///            },
    ///            {
    ///              "not": {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///              }
    ///            }
    ///          ]
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///                }
    ///              }
    ///            ]
    ///          }
    ///        },
    ///        {
    ///          "not": {
    ///            "allOf": [
    ///              {
    ///                "type": "object"
    ///              },
    ///              {
    ///                "$ref":
    /// "#/components/schemas/lists_list_item_redirect_full"
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_ip_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref":
    /// "#/components/schemas/lists_list_item_hostname_full"
    ///                }
    ///              },
    ///              {
    ///                "not": {
    ///                  "$ref": "#/components/schemas/lists_list_item_asn_full"
    ///                }
    ///              }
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
    pub enum ListsItemsListResponseCollectionResultItem {
        Variant0 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<ListsItemComment>,
            created_on: ListsCreatedOn,
            id: ListsItemId,
            ip: ListsItemIp,
            modified_on: ListsModifiedOn,
        },
        Variant1 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<ListsItemComment>,
            created_on: ListsCreatedOn,
            hostname: ListsItemHostname,
            id: ListsItemId,
            modified_on: ListsModifiedOn,
        },
        Variant2 {
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<ListsItemComment>,
            created_on: ListsCreatedOn,
            id: ListsItemId,
            modified_on: ListsModifiedOn,
            redirect: ListsItemRedirect,
        },
        Variant3 {
            asn: ListsItemAsn,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            comment: ::std::option::Option<ListsItemComment>,
            created_on: ListsCreatedOn,
            id: ListsItemId,
            modified_on: ListsModifiedOn,
        },
    }

    ///`ListsItemsUpdateRequestCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "array",
    ///  "items": {
    ///    "oneOf": [
    ///      {
    ///        "$ref": "#/components/schemas/lists_list_item_ip_comment"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/lists_list_item_redirect_comment"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/lists_list_item_hostname_comment"
    ///      },
    ///      {
    ///        "$ref": "#/components/schemas/lists_list_item_asn_comment"
    ///      }
    ///    ]
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ListsItemsUpdateRequestCollection(
        pub ::std::vec::Vec<ListsItemsUpdateRequestCollectionItem>,
    );

    impl ::std::ops::Deref for ListsItemsUpdateRequestCollection {
        type Target = ::std::vec::Vec<ListsItemsUpdateRequestCollectionItem>;
        fn deref(&self) -> &::std::vec::Vec<ListsItemsUpdateRequestCollectionItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ListsItemsUpdateRequestCollection>
        for ::std::vec::Vec<ListsItemsUpdateRequestCollectionItem>
    {
        fn from(value: ListsItemsUpdateRequestCollection) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ListsItemsUpdateRequestCollectionItem>>
        for ListsItemsUpdateRequestCollection
    {
        fn from(value: ::std::vec::Vec<ListsItemsUpdateRequestCollectionItem>) -> Self {
            Self(value)
        }
    }

    ///`ListsItemsUpdateRequestCollectionItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_ip_comment"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_redirect_comment"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_hostname_comment"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_asn_comment"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ListsItemsUpdateRequestCollectionItem {
        IpComment(ListsListItemIpComment),
        RedirectComment(ListsListItemRedirectComment),
        HostnameComment(ListsListItemHostnameComment),
        AsnComment(ListsListItemAsnComment),
    }

    impl ::std::convert::From<ListsListItemIpComment> for ListsItemsUpdateRequestCollectionItem {
        fn from(value: ListsListItemIpComment) -> Self {
            Self::IpComment(value)
        }
    }

    impl ::std::convert::From<ListsListItemRedirectComment> for ListsItemsUpdateRequestCollectionItem {
        fn from(value: ListsListItemRedirectComment) -> Self {
            Self::RedirectComment(value)
        }
    }

    impl ::std::convert::From<ListsListItemHostnameComment> for ListsItemsUpdateRequestCollectionItem {
        fn from(value: ListsListItemHostnameComment) -> Self {
            Self::HostnameComment(value)
        }
    }

    impl ::std::convert::From<ListsListItemAsnComment> for ListsItemsUpdateRequestCollectionItem {
        fn from(value: ListsListItemAsnComment) -> Self {
            Self::AsnComment(value)
        }
    }

    ///`ListsList`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_on",
    ///    "id",
    ///    "kind",
    ///    "modified_on",
    ///    "name",
    ///    "num_items",
    ///    "num_referencing_filters"
    ///  ],
    ///  "properties": {
    ///    "created_on": {
    ///      "$ref": "#/components/schemas/lists_created_on"
    ///    },
    ///    "description": {
    ///      "$ref": "#/components/schemas/lists_description"
    ///    },
    ///    "id": {
    ///      "$ref": "#/components/schemas/lists_list_id"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/lists_kind"
    ///    },
    ///    "modified_on": {
    ///      "$ref": "#/components/schemas/lists_modified_on"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/lists_name"
    ///    },
    ///    "num_items": {
    ///      "$ref": "#/components/schemas/lists_num_items"
    ///    },
    ///    "num_referencing_filters": {
    ///      "$ref": "#/components/schemas/lists_num_referencing_filters"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsList {
        pub created_on: ListsCreatedOn,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<ListsDescription>,
        pub id: ListsListId,
        pub kind: ListsKind,
        pub modified_on: ListsModifiedOn,
        pub name: ListsName,
        pub num_items: ListsNumItems,
        pub num_referencing_filters: ListsNumReferencingFilters,
    }

    impl ListsList {
        pub fn builder() -> crate::lists::builder::ListsList {
            Default::default()
        }
    }

    ///`ListsListDeleteResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "object",
    ///          "required": [
    ///            "id"
    ///          ],
    ///          "properties": {
    ///            "id": {
    ///              "$ref": "#/components/schemas/lists_list_id"
    ///            }
    ///          }
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListDeleteResponseCollection {
        pub errors: ListsMessages,
        pub messages: ListsMessages,
        pub result: ListsListDeleteResponseCollectionResult,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl ListsListDeleteResponseCollection {
        pub fn builder() -> crate::lists::builder::ListsListDeleteResponseCollection {
            Default::default()
        }
    }

    ///`ListsListDeleteResponseCollectionResult`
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
    ///      "$ref": "#/components/schemas/lists_list_id"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListDeleteResponseCollectionResult {
        pub id: ListsListId,
    }

    impl ListsListDeleteResponseCollectionResult {
        pub fn builder() -> crate::lists::builder::ListsListDeleteResponseCollectionResult {
            Default::default()
        }
    }

    ///The unique ID of the list.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The unique ID of the list.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2c0fc9fa937b11eaa1b71c4d701ab86e"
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
    pub struct ListsListId(::std::string::String);

    impl ::std::ops::Deref for ListsListId {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ListsListId> for ::std::string::String {
        fn from(value: ListsListId) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ListsListId {
        type Err = crate::lists::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            if value.chars().count() < 32usize {
                return Err("shorter than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ListsListId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ListsListId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ListsListId {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ListsListId {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::lists::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ListsListItemAsnComment`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_asn_object"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_item_comment_object"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemAsnComment {
        pub asn: ListsItemAsn,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<ListsItemComment>,
    }

    impl ListsListItemAsnComment {
        pub fn builder() -> crate::lists::builder::ListsListItemAsnComment {
            Default::default()
        }
    }

    ///`ListsListItemAsnFull`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_asn_object"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_item_base"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemAsnFull {
        pub asn: ListsItemAsn,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<ListsItemComment>,
        pub created_on: ListsCreatedOn,
        pub id: ListsItemId,
        pub modified_on: ListsModifiedOn,
    }

    impl ListsListItemAsnFull {
        pub fn builder() -> crate::lists::builder::ListsListItemAsnFull {
            Default::default()
        }
    }

    ///`ListsListItemAsnObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "asn"
    ///  ],
    ///  "properties": {
    ///    "asn": {
    ///      "$ref": "#/components/schemas/lists_item_asn"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemAsnObject {
        pub asn: ListsItemAsn,
    }

    impl ListsListItemAsnObject {
        pub fn builder() -> crate::lists::builder::ListsListItemAsnObject {
            Default::default()
        }
    }

    ///`ListsListItemHostnameComment`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_hostname_object"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_item_comment_object"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemHostnameComment {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<ListsItemComment>,
        pub hostname: ListsItemHostname,
    }

    impl ListsListItemHostnameComment {
        pub fn builder() -> crate::lists::builder::ListsListItemHostnameComment {
            Default::default()
        }
    }

    ///`ListsListItemHostnameFull`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_hostname_object"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_item_base"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemHostnameFull {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<ListsItemComment>,
        pub created_on: ListsCreatedOn,
        pub hostname: ListsItemHostname,
        pub id: ListsItemId,
        pub modified_on: ListsModifiedOn,
    }

    impl ListsListItemHostnameFull {
        pub fn builder() -> crate::lists::builder::ListsListItemHostnameFull {
            Default::default()
        }
    }

    ///`ListsListItemHostnameObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "hostname"
    ///  ],
    ///  "properties": {
    ///    "hostname": {
    ///      "$ref": "#/components/schemas/lists_item_hostname"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemHostnameObject {
        pub hostname: ListsItemHostname,
    }

    impl ListsListItemHostnameObject {
        pub fn builder() -> crate::lists::builder::ListsListItemHostnameObject {
            Default::default()
        }
    }

    ///`ListsListItemIpComment`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_ip_object"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_item_comment_object"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemIpComment {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<ListsItemComment>,
        pub ip: ListsItemIp,
    }

    impl ListsListItemIpComment {
        pub fn builder() -> crate::lists::builder::ListsListItemIpComment {
            Default::default()
        }
    }

    ///`ListsListItemIpFull`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_ip_object"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_item_base"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemIpFull {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<ListsItemComment>,
        pub created_on: ListsCreatedOn,
        pub id: ListsItemId,
        pub ip: ListsItemIp,
        pub modified_on: ListsModifiedOn,
    }

    impl ListsListItemIpFull {
        pub fn builder() -> crate::lists::builder::ListsListItemIpFull {
            Default::default()
        }
    }

    ///`ListsListItemIpObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "ip"
    ///  ],
    ///  "properties": {
    ///    "ip": {
    ///      "$ref": "#/components/schemas/lists_item_ip"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemIpObject {
        pub ip: ListsItemIp,
    }

    impl ListsListItemIpObject {
        pub fn builder() -> crate::lists::builder::ListsListItemIpObject {
            Default::default()
        }
    }

    ///`ListsListItemRedirectComment`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_redirect_object"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_item_comment_object"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemRedirectComment {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<ListsItemComment>,
        pub redirect: ListsItemRedirect,
    }

    impl ListsListItemRedirectComment {
        pub fn builder() -> crate::lists::builder::ListsListItemRedirectComment {
            Default::default()
        }
    }

    ///`ListsListItemRedirectFull`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "allOf": [
    ///    {
    ///      "$ref": "#/components/schemas/lists_list_item_redirect_object"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_item_base"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemRedirectFull {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub comment: ::std::option::Option<ListsItemComment>,
        pub created_on: ListsCreatedOn,
        pub id: ListsItemId,
        pub modified_on: ListsModifiedOn,
        pub redirect: ListsItemRedirect,
    }

    impl ListsListItemRedirectFull {
        pub fn builder() -> crate::lists::builder::ListsListItemRedirectFull {
            Default::default()
        }
    }

    ///`ListsListItemRedirectObject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "redirect"
    ///  ],
    ///  "properties": {
    ///    "redirect": {
    ///      "$ref": "#/components/schemas/lists_item_redirect"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListItemRedirectObject {
        pub redirect: ListsItemRedirect,
    }

    impl ListsListItemRedirectObject {
        pub fn builder() -> crate::lists::builder::ListsListItemRedirectObject {
            Default::default()
        }
    }

    ///`ListsListResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "$ref": "#/components/schemas/lists_list"
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_api-response-common"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListResponseCollection {
        pub errors: ListsMessages,
        pub messages: ListsMessages,
        pub result: ListsList,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl ListsListResponseCollection {
        pub fn builder() -> crate::lists::builder::ListsListResponseCollection {
            Default::default()
        }
    }

    ///`ListsListsResponseCollection`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "allOf": [
    ///    {
    ///      "type": "object",
    ///      "properties": {
    ///        "result": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/lists_list"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_api-response-collection"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsListsResponseCollection {
        pub errors: ListsMessages,
        pub messages: ListsMessages,
        pub result: ::std::vec::Vec<ListsList>,
        ///Defines whether the API call was successful.
        pub success: bool,
    }

    impl ListsListsResponseCollection {
        pub fn builder() -> crate::lists::builder::ListsListsResponseCollection {
            Default::default()
        }
    }

    ///`ListsMessages`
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
    pub struct ListsMessages(pub ::std::vec::Vec<ListsMessagesItem>);

    impl ::std::ops::Deref for ListsMessages {
        type Target = ::std::vec::Vec<ListsMessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<ListsMessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<ListsMessages> for ::std::vec::Vec<ListsMessagesItem> {
        fn from(value: ListsMessages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<ListsMessagesItem>> for ListsMessages {
        fn from(value: ::std::vec::Vec<ListsMessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`ListsMessagesItem`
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
    pub struct ListsMessagesItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl ListsMessagesItem {
        pub fn builder() -> crate::lists::builder::ListsMessagesItem {
            Default::default()
        }
    }

    ///An informative name for the list. Use this name in filter and rule
    /// expressions.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An informative name for the list. Use this name in
    /// filter and rule expressions.",
    ///  "examples": [
    ///    "list1"
    ///  ],
    ///  "type": "string",
    ///  "maxLength": 50,
    ///  "pattern": "^[a-zA-Z0-9_]+$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct ListsName(::std::string::String);

    impl ::std::ops::Deref for ListsName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<ListsName> for ::std::string::String {
        fn from(value: ListsName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for ListsName {
        type Err = crate::lists::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            if value.chars().count() > 50usize {
                return Err("longer than 50 characters".into());
            }
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| ::regress::Regex::new("^[a-zA-Z0-9_]+$").unwrap());
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-zA-Z0-9_]+$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for ListsName {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ListsName {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ListsName {
        type Error = crate::lists::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::lists::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for ListsName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::lists::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`ListsNumItems`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of items in the list.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    10
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ListsNumItems(pub f64);

    impl ::std::ops::Deref for ListsNumItems {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<ListsNumItems> for f64 {
        fn from(value: ListsNumItems) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for ListsNumItems {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ListsNumItems {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ListsNumItems {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ListsNumItems {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ListsNumItems {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ListsNumReferencingFilters`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The number of [filters](/api/resources/filters/)
    /// referencing the list.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    2
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct ListsNumReferencingFilters(pub f64);

    impl ::std::ops::Deref for ListsNumReferencingFilters {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<ListsNumReferencingFilters> for f64 {
        fn from(value: ListsNumReferencingFilters) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for ListsNumReferencingFilters {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for ListsNumReferencingFilters {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for ListsNumReferencingFilters {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for ListsNumReferencingFilters {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for ListsNumReferencingFilters {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`ListsOperation`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref":
    /// "#/components/schemas/lists_bulk_operation_pending_or_running"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_bulk_operation_completed"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/lists_bulk_operation_failed"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum ListsOperation {
        PendingOrRunning(ListsBulkOperationPendingOrRunning),
        Completed(ListsBulkOperationCompleted),
        Failed(ListsBulkOperationFailed),
    }

    impl ::std::convert::From<ListsBulkOperationPendingOrRunning> for ListsOperation {
        fn from(value: ListsBulkOperationPendingOrRunning) -> Self {
            Self::PendingOrRunning(value)
        }
    }

    impl ::std::convert::From<ListsBulkOperationCompleted> for ListsOperation {
        fn from(value: ListsBulkOperationCompleted) -> Self {
            Self::Completed(value)
        }
    }

    impl ::std::convert::From<ListsBulkOperationFailed> for ListsOperation {
        fn from(value: ListsBulkOperationFailed) -> Self {
            Self::Failed(value)
        }
    }

    ///`ListsUpdateAListBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "description": {
    ///      "$ref": "#/components/schemas/lists_description"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ListsUpdateAListBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<ListsDescription>,
    }

    impl ::std::default::Default for ListsUpdateAListBody {
        fn default() -> Self {
            Self {
                description: Default::default(),
            }
        }
    }

    impl ListsUpdateAListBody {
        pub fn builder() -> crate::lists::builder::ListsUpdateAListBody {
            Default::default()
        }
    }
