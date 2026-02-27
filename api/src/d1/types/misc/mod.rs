use crate::d1::types::*;

    ///Account identifier tag.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Account identifier tag.",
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
    pub struct D1AccountIdentifier(::std::string::String);

    impl ::std::ops::Deref for D1AccountIdentifier {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<D1AccountIdentifier> for ::std::string::String {
        fn from(value: D1AccountIdentifier) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for D1AccountIdentifier {
        type Err = crate::d1::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            if value.chars().count() > 32usize {
                return Err("longer than 32 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for D1AccountIdentifier {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for D1AccountIdentifier {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for D1AccountIdentifier {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for D1AccountIdentifier {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::d1::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`D1ApiResponseCommon`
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
    ///      "$ref": "#/components/schemas/d1_messages"
    ///    },
    ///    "messages": {
    ///      "$ref": "#/components/schemas/d1_messages"
    ///    },
    ///    "result": {
    ///      "type": "object"
    ///    },
    ///    "success": {
    ///      "description": "Whether the API call was successful",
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
    pub struct D1ApiResponseCommon {
        pub errors: D1Messages,
        pub messages: D1Messages,
        pub result: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///Whether the API call was successful
        pub success: bool,
    }

    impl D1ApiResponseCommon {
        pub fn builder() -> crate::d1::builder::D1ApiResponseCommon {
            Default::default()
        }
    }

    ///`D1ApiResponseCommonFailure`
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
    ///          "$ref": "#/components/schemas/d1_messages"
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
    ///          "$ref": "#/components/schemas/d1_messages"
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
    ///      "description": "Whether the API call was successful",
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
    pub struct D1ApiResponseCommonFailure {
        pub errors: ::std::vec::Vec<D1ApiResponseCommonFailureErrorsItem>,
        pub messages: D1Messages,
        pub result: (),
        ///Whether the API call was successful
        pub success: bool,
    }

    impl D1ApiResponseCommonFailure {
        pub fn builder() -> crate::d1::builder::D1ApiResponseCommonFailure {
            Default::default()
        }
    }

    ///`D1ApiResponseCommonFailureErrorsItem`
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
    pub struct D1ApiResponseCommonFailureErrorsItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl D1ApiResponseCommonFailureErrorsItem {
        pub fn builder() -> crate::d1::builder::D1ApiResponseCommonFailureErrorsItem {
            Default::default()
        }
    }

    ///A single query object or a batch query object
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A single query object or a batch query object",
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/d1_single-query"
    ///    },
    ///    {
    ///      "title": "multiple queries",
    ///      "type": "object",
    ///      "required": [
    ///        "batch"
    ///      ],
    ///      "properties": {
    ///        "batch": {
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/d1_single-query"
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
    pub enum D1BatchQuery {
        D1SingleQuery(D1SingleQuery),
        MultipleQueries {
            batch: ::std::vec::Vec<D1SingleQuery>,
        },
    }

    impl ::std::convert::From<D1SingleQuery> for D1BatchQuery {
        fn from(value: D1SingleQuery) -> Self {
            Self::D1SingleQuery(value)
        }
    }

    ///Specifies the timestamp the resource was created as an ISO8601 string.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Specifies the timestamp the resource was created as an
    /// ISO8601 string.",
    ///  "readOnly": true,
    ///  "examples": [
    ///    "2022-11-15T18:25:44.442097Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct D1CreatedAt(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for D1CreatedAt {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<D1CreatedAt> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: D1CreatedAt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for D1CreatedAt {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for D1CreatedAt {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for D1CreatedAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for D1CreatedAt {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for D1CreatedAt {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///The details of the D1 database.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The details of the D1 database.",
    ///  "type": "object",
    ///  "properties": {
    ///    "created_at": {
    ///      "$ref": "#/components/schemas/d1_created-at"
    ///    },
    ///    "file_size": {
    ///      "$ref": "#/components/schemas/d1_file-size"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/d1_database-name"
    ///    },
    ///    "num_tables": {
    ///      "$ref": "#/components/schemas/d1_table-count"
    ///    },
    ///    "read_replication": {
    ///      "$ref": "#/components/schemas/d1_read-replication-details"
    ///    },
    ///    "uuid": {
    ///      "$ref": "#/components/schemas/d1_database-identifier"
    ///    },
    ///    "version": {
    ///      "$ref": "#/components/schemas/d1_database-version"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1DatabaseDetailsResponse {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_at: ::std::option::Option<D1CreatedAt>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub file_size: ::std::option::Option<D1FileSize>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<D1DatabaseName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub num_tables: ::std::option::Option<D1TableCount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub read_replication: ::std::option::Option<D1ReadReplicationDetails>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub uuid: ::std::option::Option<D1DatabaseIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub version: ::std::option::Option<D1DatabaseVersion>,
    }

    impl ::std::default::Default for D1DatabaseDetailsResponse {
        fn default() -> Self {
            Self {
                created_at: Default::default(),
                file_size: Default::default(),
                name: Default::default(),
                num_tables: Default::default(),
                read_replication: Default::default(),
                uuid: Default::default(),
                version: Default::default(),
            }
        }
    }

    impl D1DatabaseDetailsResponse {
        pub fn builder() -> crate::d1::builder::D1DatabaseDetailsResponse {
            Default::default()
        }
    }

    ///D1 database name.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "D1 database name.",
    ///  "examples": [
    ///    "my-database"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^[a-zA-Z0-9][a-zA-Z0-9_-]*$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct D1DatabaseName(::std::string::String);

    impl ::std::ops::Deref for D1DatabaseName {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<D1DatabaseName> for ::std::string::String {
        fn from(value: D1DatabaseName) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for D1DatabaseName {
        type Err = crate::d1::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^[a-zA-Z0-9][a-zA-Z0-9_-]*$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^[a-zA-Z0-9][a-zA-Z0-9_-]*$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for D1DatabaseName {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for D1DatabaseName {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for D1DatabaseName {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for D1DatabaseName {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::d1::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`D1DatabaseResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "created_at": {
    ///      "$ref": "#/components/schemas/d1_created-at"
    ///    },
    ///    "name": {
    ///      "$ref": "#/components/schemas/d1_database-name"
    ///    },
    ///    "uuid": {
    ///      "$ref": "#/components/schemas/d1_database-identifier"
    ///    },
    ///    "version": {
    ///      "$ref": "#/components/schemas/d1_database-version"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1DatabaseResponse {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub created_at: ::std::option::Option<D1CreatedAt>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<D1DatabaseName>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub uuid: ::std::option::Option<D1DatabaseIdentifier>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub version: ::std::option::Option<D1DatabaseVersion>,
    }

    impl ::std::default::Default for D1DatabaseResponse {
        fn default() -> Self {
            Self {
                created_at: Default::default(),
                name: Default::default(),
                uuid: Default::default(),
                version: Default::default(),
            }
        }
    }

    impl D1DatabaseResponse {
        pub fn builder() -> crate::d1::builder::D1DatabaseResponse {
            Default::default()
        }
    }

    ///`D1DatabaseUpdatePartialRequestBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "read_replication": {
    ///      "description": "Configuration for D1 read replication.",
    ///      "type": "object",
    ///      "required": [
    ///        "mode"
    ///      ],
    ///      "properties": {
    ///        "mode": {
    ///          "$ref": "#/components/schemas/d1_read-replication-mode"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1DatabaseUpdatePartialRequestBody {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub read_replication:
            ::std::option::Option<D1DatabaseUpdatePartialRequestBodyReadReplication>,
    }

    impl ::std::default::Default for D1DatabaseUpdatePartialRequestBody {
        fn default() -> Self {
            Self {
                read_replication: Default::default(),
            }
        }
    }

    impl D1DatabaseUpdatePartialRequestBody {
        pub fn builder() -> crate::d1::builder::D1DatabaseUpdatePartialRequestBody {
            Default::default()
        }
    }

    ///Configuration for D1 read replication.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configuration for D1 read replication.",
    ///  "type": "object",
    ///  "required": [
    ///    "mode"
    ///  ],
    ///  "properties": {
    ///    "mode": {
    ///      "$ref": "#/components/schemas/d1_read-replication-mode"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1DatabaseUpdatePartialRequestBodyReadReplication {
        pub mode: D1ReadReplicationMode,
    }

    impl D1DatabaseUpdatePartialRequestBodyReadReplication {
        pub fn builder() -> crate::d1::builder::D1DatabaseUpdatePartialRequestBodyReadReplication {
            Default::default()
        }
    }

    ///`D1DatabaseUpdateRequestBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "read_replication"
    ///  ],
    ///  "properties": {
    ///    "read_replication": {
    ///      "description": "Configuration for D1 read replication.",
    ///      "type": "object",
    ///      "required": [
    ///        "mode"
    ///      ],
    ///      "properties": {
    ///        "mode": {
    ///          "$ref": "#/components/schemas/d1_read-replication-mode"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1DatabaseUpdateRequestBody {
        pub read_replication: D1DatabaseUpdateRequestBodyReadReplication,
    }

    impl D1DatabaseUpdateRequestBody {
        pub fn builder() -> crate::d1::builder::D1DatabaseUpdateRequestBody {
            Default::default()
        }
    }

    ///Configuration for D1 read replication.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configuration for D1 read replication.",
    ///  "type": "object",
    ///  "required": [
    ///    "mode"
    ///  ],
    ///  "properties": {
    ///    "mode": {
    ///      "$ref": "#/components/schemas/d1_read-replication-mode"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1DatabaseUpdateRequestBodyReadReplication {
        pub mode: D1ReadReplicationMode,
    }

    impl D1DatabaseUpdateRequestBodyReadReplication {
        pub fn builder() -> crate::d1::builder::D1DatabaseUpdateRequestBodyReadReplication {
            Default::default()
        }
    }

    ///`D1DatabaseVersion`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    "production"
    ///  ],
    ///  "type": "string",
    ///  "pattern": "^(alpha|beta|production)$",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct D1DatabaseVersion(::std::string::String);

    impl ::std::ops::Deref for D1DatabaseVersion {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<D1DatabaseVersion> for ::std::string::String {
        fn from(value: D1DatabaseVersion) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for D1DatabaseVersion {
        type Err = crate::d1::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
                ::std::sync::LazyLock::new(|| {
                    ::regress::Regex::new("^(alpha|beta|production)$").unwrap()
                });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^(alpha|beta|production)$\"".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for D1DatabaseVersion {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for D1DatabaseVersion {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for D1DatabaseVersion {
        type Error = crate::d1::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::d1::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for D1DatabaseVersion {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::d1::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`D1ExportDatabaseBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "output_format"
    ///  ],
    ///  "properties": {
    ///    "current_bookmark": {
    ///      "description": "To poll an in-progress export, provide the current
    /// bookmark (returned by your first polling response)",
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "dump_options": {
    ///      "type": "object",
    ///      "properties": {
    ///        "no_data": {
    ///          "description": "Export only the table definitions, not their
    /// contents",
    ///          "type": "boolean",
    ///          "x-auditable": true
    ///        },
    ///        "no_schema": {
    ///          "description": "Export only each table's contents, not its
    /// definition",
    ///          "type": "boolean",
    ///          "x-auditable": true
    ///        },
    ///        "tables": {
    ///          "description": "Filter the export to just one or more tables.
    /// Passing an empty array is the same as not passing anything and means:
    /// export all tables.",
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string",
    ///            "x-auditable": true
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "output_format": {
    ///      "description": "Specifies that you will poll this endpoint until
    /// the export completes",
    ///      "type": "string",
    ///      "enum": [
    ///        "polling"
    ///      ],
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1ExportDatabaseBody {
        ///To poll an in-progress export, provide the current bookmark
        /// (returned by your first polling response)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub current_bookmark: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub dump_options: ::std::option::Option<D1ExportDatabaseBodyDumpOptions>,
        ///Specifies that you will poll this endpoint until the export
        /// completes
        pub output_format: D1ExportDatabaseBodyOutputFormat,
    }

    impl D1ExportDatabaseBody {
        pub fn builder() -> crate::d1::builder::D1ExportDatabaseBody {
            Default::default()
        }
    }

    ///`D1ExportDatabaseBodyDumpOptions`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "no_data": {
    ///      "description": "Export only the table definitions, not their
    /// contents",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "no_schema": {
    ///      "description": "Export only each table's contents, not its
    /// definition",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "tables": {
    ///      "description": "Filter the export to just one or more tables.
    /// Passing an empty array is the same as not passing anything and means:
    /// export all tables.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "x-auditable": true
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1ExportDatabaseBodyDumpOptions {
        ///Export only the table definitions, not their contents
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub no_data: ::std::option::Option<bool>,
        ///Export only each table's contents, not its definition
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub no_schema: ::std::option::Option<bool>,
        ///Filter the export to just one or more tables. Passing an empty array
        /// is the same as not passing anything and means: export all tables.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub tables: ::std::vec::Vec<::std::string::String>,
    }

    impl ::std::default::Default for D1ExportDatabaseBodyDumpOptions {
        fn default() -> Self {
            Self {
                no_data: Default::default(),
                no_schema: Default::default(),
                tables: Default::default(),
            }
        }
    }

    impl D1ExportDatabaseBodyDumpOptions {
        pub fn builder() -> crate::d1::builder::D1ExportDatabaseBodyDumpOptions {
            Default::default()
        }
    }

    ///`D1FileSize`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The D1 database's size, in bytes.",
    ///  "examples": [
    ///    12
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct D1FileSize(pub f64);

    impl ::std::ops::Deref for D1FileSize {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<D1FileSize> for f64 {
        fn from(value: D1FileSize) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for D1FileSize {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for D1FileSize {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for D1FileSize {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for D1FileSize {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for D1FileSize {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///`D1GetDatabaseDatabaseId`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "$ref": "#/components/schemas/d1_database-identifier"
    ///    },
    ///    {
    ///      "$ref": "#/components/schemas/d1_database-name"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum D1GetDatabaseDatabaseId {
        Identifier(D1DatabaseIdentifier),
        Name(D1DatabaseName),
    }

    impl ::std::fmt::Display for D1GetDatabaseDatabaseId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match self {
                Self::Identifier(x) => x.fmt(f),
                Self::Name(x) => x.fmt(f),
            }
        }
    }

    impl ::std::convert::From<D1DatabaseIdentifier> for D1GetDatabaseDatabaseId {
        fn from(value: D1DatabaseIdentifier) -> Self {
            Self::Identifier(value)
        }
    }

    impl ::std::convert::From<D1DatabaseName> for D1GetDatabaseDatabaseId {
        fn from(value: D1DatabaseName) -> Self {
            Self::Name(value)
        }
    }

    ///`D1ImportDatabaseBody`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "oneOf": [
    ///    {
    ///      "title": "init",
    ///      "type": "object",
    ///      "required": [
    ///        "action",
    ///        "etag"
    ///      ],
    ///      "properties": {
    ///        "action": {
    ///          "description": "Indicates you have a new SQL file to upload.",
    ///          "type": "string",
    ///          "enum": [
    ///            "init"
    ///          ],
    ///          "x-auditable": true
    ///        },
    ///        "etag": {
    ///          "description": "Required when action is 'init' or 'ingest'. An
    /// md5 hash of the file you're uploading. Used to check if it already
    /// exists, and validate its contents before ingesting.",
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "ingest",
    ///      "type": "object",
    ///      "required": [
    ///        "action",
    ///        "etag",
    ///        "filename"
    ///      ],
    ///      "properties": {
    ///        "action": {
    ///          "description": "Indicates you've finished uploading to tell the
    /// D1 to start consuming it",
    ///          "type": "string",
    ///          "enum": [
    ///            "ingest"
    ///          ],
    ///          "x-auditable": true
    ///        },
    ///        "etag": {
    ///          "description": "An md5 hash of the file you're uploading. Used
    /// to check if it already exists, and validate its contents before
    /// ingesting.",
    ///          "type": "string",
    ///          "x-auditable": true
    ///        },
    ///        "filename": {
    ///          "description": "The filename you have successfully uploaded.",
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    },
    ///    {
    ///      "title": "poll",
    ///      "type": "object",
    ///      "required": [
    ///        "action",
    ///        "current_bookmark"
    ///      ],
    ///      "properties": {
    ///        "action": {
    ///          "description": "Indicates you've finished uploading to tell the
    /// D1 to start consuming it",
    ///          "type": "string",
    ///          "enum": [
    ///            "poll"
    ///          ],
    ///          "x-auditable": true
    ///        },
    ///        "current_bookmark": {
    ///          "description": "This identifies the currently-running import,
    /// checking its status.",
    ///          "type": "string",
    ///          "x-auditable": true
    ///        }
    ///      }
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(tag = "action")]
    pub enum D1ImportDatabaseBody {
        ///init
        #[serde(rename = "init")]
        Init {
            ///Required when action is 'init' or 'ingest'. An md5 hash of the
            /// file you're uploading. Used to check if it already exists, and
            /// validate its contents before ingesting.
            etag: ::std::string::String,
        },
        ///ingest
        #[serde(rename = "ingest")]
        Ingest {
            ///An md5 hash of the file you're uploading. Used to check if it
            /// already exists, and validate its contents before ingesting.
            etag: ::std::string::String,
            ///The filename you have successfully uploaded.
            filename: ::std::string::String,
        },
        ///poll
        #[serde(rename = "poll")]
        Poll {
            ///This identifies the currently-running import, checking its
            /// status.
            current_bookmark: ::std::string::String,
        },
    }

    ///`D1Messages`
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
    pub struct D1Messages(pub ::std::vec::Vec<D1MessagesItem>);

    impl ::std::ops::Deref for D1Messages {
        type Target = ::std::vec::Vec<D1MessagesItem>;
        fn deref(&self) -> &::std::vec::Vec<D1MessagesItem> {
            &self.0
        }
    }

    impl ::std::convert::From<D1Messages> for ::std::vec::Vec<D1MessagesItem> {
        fn from(value: D1Messages) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<D1MessagesItem>> for D1Messages {
        fn from(value: ::std::vec::Vec<D1MessagesItem>) -> Self {
            Self(value)
        }
    }

    ///`D1MessagesItem`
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
    pub struct D1MessagesItem {
        pub code: i64,
        pub message: ::std::string::String,
    }

    impl D1MessagesItem {
        pub fn builder() -> crate::d1::builder::D1MessagesItem {
            Default::default()
        }
    }

    ///`D1Params`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    [
    ///      "firstParam",
    ///      "secondParam"
    ///    ]
    ///  ],
    ///  "type": "array",
    ///  "items": {
    ///    "type": "string"
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct D1Params(pub ::std::vec::Vec<::std::string::String>);

    impl ::std::ops::Deref for D1Params {
        type Target = ::std::vec::Vec<::std::string::String>;
        fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
            &self.0
        }
    }

    impl ::std::convert::From<D1Params> for ::std::vec::Vec<::std::string::String> {
        fn from(value: D1Params) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for D1Params {
        fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
            Self(value)
        }
    }

    ///`D1QueryMeta`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "changed_db": {
    ///      "description": "Denotes if the database has been altered in some
    /// way, like deleting rows.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "changes": {
    ///      "description": "Rough indication of how many rows were modified by
    /// the query, as provided by SQLite's `sqlite3_total_changes()`.",
    ///      "type": "number",
    ///      "x-auditable": true
    ///    },
    ///    "duration": {
    ///      "description": "The duration of the SQL query execution inside the
    /// database. Does not include any network communication.",
    ///      "type": "number",
    ///      "x-auditable": true
    ///    },
    ///    "last_row_id": {
    ///      "description": "The row ID of the last inserted row in a table with
    /// an `INTEGER PRIMARY KEY` as provided by SQLite. Tables created with
    /// `WITHOUT ROWID` do not populate this.",
    ///      "type": "number",
    ///      "x-auditable": true
    ///    },
    ///    "rows_read": {
    ///      "description": "Number of rows read during the SQL query execution,
    /// including indices (not all rows are necessarily returned).",
    ///      "type": "number",
    ///      "x-auditable": true
    ///    },
    ///    "rows_written": {
    ///      "description": "Number of rows written during the SQL query
    /// execution, including indices.",
    ///      "type": "number",
    ///      "x-auditable": true
    ///    },
    ///    "served_by_colo": {
    ///      "$ref": "#/components/schemas/d1_served-by-colo"
    ///    },
    ///    "served_by_primary": {
    ///      "description": "Denotes if the query has been handled by the
    /// database primary instance.",
    ///      "type": "boolean",
    ///      "x-auditable": true
    ///    },
    ///    "served_by_region": {
    ///      "$ref": "#/components/schemas/d1_served-by-region"
    ///    },
    ///    "size_after": {
    ///      "description": "Size of the database after the query committed, in
    /// bytes.",
    ///      "type": "number",
    ///      "x-auditable": true
    ///    },
    ///    "timings": {
    ///      "description": "Various durations for the query.",
    ///      "type": "object",
    ///      "properties": {
    ///        "sql_duration_ms": {
    ///          "description": "The duration of the SQL query execution inside
    /// the database. Does not include any network communication.",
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
    pub struct D1QueryMeta {
        ///Denotes if the database has been altered in some way, like deleting
        /// rows.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub changed_db: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub changes: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub duration: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub last_row_id: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rows_read: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub rows_written: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub served_by_colo: ::std::option::Option<D1ServedByColo>,
        ///Denotes if the query has been handled by the database primary
        /// instance.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub served_by_primary: ::std::option::Option<bool>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub served_by_region: ::std::option::Option<D1ServedByRegion>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub size_after: ::std::option::Option<f64>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub timings: ::std::option::Option<D1QueryMetaTimings>,
    }

    impl ::std::default::Default for D1QueryMeta {
        fn default() -> Self {
            Self {
                changed_db: Default::default(),
                changes: Default::default(),
                duration: Default::default(),
                last_row_id: Default::default(),
                rows_read: Default::default(),
                rows_written: Default::default(),
                served_by_colo: Default::default(),
                served_by_primary: Default::default(),
                served_by_region: Default::default(),
                size_after: Default::default(),
                timings: Default::default(),
            }
        }
    }

    impl D1QueryMeta {
        pub fn builder() -> crate::d1::builder::D1QueryMeta {
            Default::default()
        }
    }

    ///Various durations for the query.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Various durations for the query.",
    ///  "type": "object",
    ///  "properties": {
    ///    "sql_duration_ms": {
    ///      "description": "The duration of the SQL query execution inside the
    /// database. Does not include any network communication.",
    ///      "type": "number",
    ///      "x-auditable": true
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1QueryMetaTimings {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sql_duration_ms: ::std::option::Option<f64>,
    }

    impl ::std::default::Default for D1QueryMetaTimings {
        fn default() -> Self {
            Self {
                sql_duration_ms: Default::default(),
            }
        }
    }

    impl D1QueryMetaTimings {
        pub fn builder() -> crate::d1::builder::D1QueryMetaTimings {
            Default::default()
        }
    }

    ///`D1QueryResultResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "meta": {
    ///      "$ref": "#/components/schemas/d1_query-meta"
    ///    },
    ///    "results": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object"
    ///      }
    ///    },
    ///    "success": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1QueryResultResponse {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub meta: ::std::option::Option<D1QueryMeta>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub results: ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub success: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for D1QueryResultResponse {
        fn default() -> Self {
            Self {
                meta: Default::default(),
                results: Default::default(),
                success: Default::default(),
            }
        }
    }

    impl D1QueryResultResponse {
        pub fn builder() -> crate::d1::builder::D1QueryResultResponse {
            Default::default()
        }
    }

    ///`D1RawResultResponse`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "meta": {
    ///      "$ref": "#/components/schemas/d1_query-meta"
    ///    },
    ///    "results": {
    ///      "type": "object",
    ///      "properties": {
    ///        "columns": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "string"
    ///          }
    ///        },
    ///        "rows": {
    ///          "type": "array",
    ///          "items": {
    ///            "type": "array",
    ///            "items": {
    ///              "anyOf": [
    ///                {
    ///                  "type": "number"
    ///                },
    ///                {
    ///                  "type": "string"
    ///                },
    ///                {
    ///                  "type": "object"
    ///                }
    ///              ]
    ///            }
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "success": {
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1RawResultResponse {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub meta: ::std::option::Option<D1QueryMeta>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub results: ::std::option::Option<D1RawResultResponseResults>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub success: ::std::option::Option<bool>,
    }

    impl ::std::default::Default for D1RawResultResponse {
        fn default() -> Self {
            Self {
                meta: Default::default(),
                results: Default::default(),
                success: Default::default(),
            }
        }
    }

    impl D1RawResultResponse {
        pub fn builder() -> crate::d1::builder::D1RawResultResponse {
            Default::default()
        }
    }

    ///`D1RawResultResponseResults`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "columns": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "rows": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "array",
    ///        "items": {
    ///          "anyOf": [
    ///            {
    ///              "type": "number"
    ///            },
    ///            {
    ///              "type": "string"
    ///            },
    ///            {
    ///              "type": "object"
    ///            }
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1RawResultResponseResults {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub columns: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub rows: ::std::vec::Vec<::std::vec::Vec<D1RawResultResponseResultsRowsItemItem>>,
    }

    impl ::std::default::Default for D1RawResultResponseResults {
        fn default() -> Self {
            Self {
                columns: Default::default(),
                rows: Default::default(),
            }
        }
    }

    impl D1RawResultResponseResults {
        pub fn builder() -> crate::d1::builder::D1RawResultResponseResults {
            Default::default()
        }
    }

    ///`D1RawResultResponseResultsRowsItemItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "anyOf": [
    ///    {
    ///      "type": "number"
    ///    },
    ///    {
    ///      "type": "string"
    ///    },
    ///    {
    ///      "type": "object"
    ///    }
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(untagged)]
    pub enum D1RawResultResponseResultsRowsItemItem {
        Number(f64),
        String(::std::string::String),
        Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
    }

    impl ::std::convert::From<f64> for D1RawResultResponseResultsRowsItemItem {
        fn from(value: f64) -> Self {
            Self::Number(value)
        }
    }

    ///Configuration for D1 read replication.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Configuration for D1 read replication.",
    ///  "type": "object",
    ///  "required": [
    ///    "mode"
    ///  ],
    ///  "properties": {
    ///    "mode": {
    ///      "$ref": "#/components/schemas/d1_read-replication-mode"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1ReadReplicationDetails {
        pub mode: D1ReadReplicationMode,
    }

    impl D1ReadReplicationDetails {
        pub fn builder() -> crate::d1::builder::D1ReadReplicationDetails {
            Default::default()
        }
    }

    ///A single query with or without parameters
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "title": "single query",
    ///  "description": "A single query with or without parameters",
    ///  "type": "object",
    ///  "required": [
    ///    "sql"
    ///  ],
    ///  "properties": {
    ///    "params": {
    ///      "$ref": "#/components/schemas/d1_params"
    ///    },
    ///    "sql": {
    ///      "$ref": "#/components/schemas/d1_sql"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1SingleQuery {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub params: ::std::option::Option<D1Params>,
        pub sql: D1Sql,
    }

    impl D1SingleQuery {
        pub fn builder() -> crate::d1::builder::D1SingleQuery {
            Default::default()
        }
    }

    ///`D1TableCount`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "examples": [
    ///    12
    ///  ],
    ///  "type": "number",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct D1TableCount(pub f64);

    impl ::std::ops::Deref for D1TableCount {
        type Target = f64;
        fn deref(&self) -> &f64 {
            &self.0
        }
    }

    impl ::std::convert::From<D1TableCount> for f64 {
        fn from(value: D1TableCount) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<f64> for D1TableCount {
        fn from(value: f64) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for D1TableCount {
        type Err = <f64 as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for D1TableCount {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for D1TableCount {
        type Error = <f64 as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for D1TableCount {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }

    ///Response from a time travel restore operation.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Response from a time travel restore operation.",
    ///  "type": "object",
    ///  "properties": {
    ///    "bookmark": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/d1_time-travel-bookmark"
    ///        },
    ///        {
    ///          "description": "The new bookmark representing the state of the
    /// database after the restore operation."
    ///        }
    ///      ]
    ///    },
    ///    "message": {
    ///      "description": "A message describing the result of the restore
    /// operation.",
    ///      "examples": [
    ///        "Database restored successfully"
    ///      ],
    ///      "type": "string",
    ///      "x-auditable": true
    ///    },
    ///    "previous_bookmark": {
    ///      "allOf": [
    ///        {
    ///          "$ref": "#/components/schemas/d1_time-travel-bookmark"
    ///        },
    ///        {
    ///          "description": "The bookmark representing the state of the
    /// database before the restore operation. Can be used to undo the restore
    /// if needed."
    ///        }
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct D1TimeTravelRestoreResponse {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub bookmark: ::std::option::Option<D1TimeTravelBookmark>,
        ///A message describing the result of the restore operation.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub message: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub previous_bookmark: ::std::option::Option<D1TimeTravelBookmark>,
    }

    impl ::std::default::Default for D1TimeTravelRestoreResponse {
        fn default() -> Self {
            Self {
                bookmark: Default::default(),
                message: Default::default(),
                previous_bookmark: Default::default(),
            }
        }
    }

    impl D1TimeTravelRestoreResponse {
        pub fn builder() -> crate::d1::builder::D1TimeTravelRestoreResponse {
            Default::default()
        }
    }

    ///An ISO 8601 timestamp used for time travel operations. The database will
    /// be restored to the nearest available bookmark at or before this
    /// timestamp.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "An ISO 8601 timestamp used for time travel operations.
    /// The database will be restored to the nearest available bookmark at or
    /// before this timestamp.",
    ///  "examples": [
    ///    "2024-01-15T12:00:00Z"
    ///  ],
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "x-auditable": true
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct D1TimeTravelTimestamp(pub ::chrono::DateTime<::chrono::offset::Utc>);

    impl ::std::ops::Deref for D1TimeTravelTimestamp {
        type Target = ::chrono::DateTime<::chrono::offset::Utc>;
        fn deref(&self) -> &::chrono::DateTime<::chrono::offset::Utc> {
            &self.0
        }
    }

    impl ::std::convert::From<D1TimeTravelTimestamp> for ::chrono::DateTime<::chrono::offset::Utc> {
        fn from(value: D1TimeTravelTimestamp) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<::chrono::DateTime<::chrono::offset::Utc>> for D1TimeTravelTimestamp {
        fn from(value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
            Self(value)
        }
    }

    impl ::std::str::FromStr for D1TimeTravelTimestamp {
        type Err = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
            Ok(Self(value.parse()?))
        }
    }

    impl ::std::convert::TryFrom<&str> for D1TimeTravelTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<String> for D1TimeTravelTimestamp {
        type Error = <::chrono::DateTime<::chrono::offset::Utc> as ::std::str::FromStr>::Err;
        fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
            value.parse()
        }
    }

    impl ::std::fmt::Display for D1TimeTravelTimestamp {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            self.0.fmt(f)
        }
    }
